//! Hotplug rescan path.
//!
//! Triggered from `UdevEvent::Changed`. Three responsibilities:
//!   1. Drop every `OutputDevice` whose specific connector is no longer
//!      `Connected` (laptop dock unplug, monitor cable pulled).
//!   2. Migrate clients that lived on the removed monitor to a
//!      surviving one — without this they keep `c.monitor = <stale>`
//!      and disappear from the layout.
//!   3. Add new `OutputDevice`s for connectors that just came up.
//!      Each fresh device gets an initial `render_frame` + `queue_frame`
//!      so the new monitor lights up without waiting for the next
//!      repaint timer tick.

use std::{cell::RefCell, rc::Rc};

use smithay::{
    backend::{
        allocator::gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        drm::{
            DrmDevice, DrmDeviceFd, DrmNode,
            compositor::{DrmCompositor, FrameFlags},
            exporter::gbm::GbmFramebufferExporter,
        },
    },
    output::{Mode as OutputMode, Output, PhysicalProperties, Subpixel},
    reexports::drm::control::{Device as DrmDeviceTrait, connector, crtc},
};
use tracing::{info, warn};

use super::{
    BackendData, GammaProps, OutputDevice, build_render_elements,
    helpers::{find_crtc, smithay_transform},
    mode::select_drm_mode,
};
use crate::state::MargoState;

pub(super) fn rescan_outputs(backend_data: &Rc<RefCell<BackendData>>, state: &mut MargoState) {
    let mut bd = backend_data.borrow_mut();
    // While the session is paused another DRM master owns KMS: new outputs
    // couldn't be set up and a connector read can be mid-change. The resume
    // runs this rescan again.
    if !super::session::kms_usable(&bd.drm) {
        tracing::debug!("output rescan skipped: session paused");
        return;
    }
    // Phase 1: remove disconnected outputs.
    let BackendData {
        renderer: _,
        outputs,
        non_desktop_connectors,
        drm,
        gbm: _,
        primary_node: _,
        renderer_formats: _,
        session: _,
        mirror_frame_pending: _,
    } = &mut *bd;

    // Withdraw lease offers for unplugged non-desktop connectors.
    non_desktop_connectors.retain(|conn| {
        let connected = drm
            .get_connector(*conn, false)
            .map(|c| c.state() == connector::State::Connected)
            .unwrap_or(false);
        if !connected {
            tracing::info!(
                ?conn,
                "non-desktop connector unplugged; withdrawing lease offer"
            );
            if let Some(ls) = state.protocols.drm_lease.as_mut() {
                ls.withdraw_connector(*conn);
            }
        }
        connected
    });

    let mut to_remove: Vec<crtc::Handle> = Vec::new();
    for (crtc_h, od) in outputs.iter() {
        let still_connected = drm
            .get_connector(od.connector, false)
            .map(|c| c.state() == connector::State::Connected)
            .unwrap_or(false);
        if !still_connected {
            tracing::info!(
                output = %od.output.name(),
                crtc = ?crtc_h,
                "output disconnected",
            );
            to_remove.push(*crtc_h);
        }
    }

    let removed_outputs: Vec<Output> = to_remove
        .into_iter()
        .filter_map(|crtc_h| outputs.remove(&crtc_h).map(|od| od.output))
        .collect();
    drop(bd);

    for output in &removed_outputs {
        // End a mirror using it first, so a lost source's target is back
        // in the layout before clients migrate.
        state.mirror_output_unplugged(&output.name());
        migrate_clients_off_output(state, output);
        state.remove_output(output);
    }

    // Phase 2: add newly-connected outputs.
    let mut added_any = false;
    let mut bd = backend_data.borrow_mut();
    let used_crtcs: std::collections::HashSet<crtc::Handle> = bd.outputs.keys().copied().collect();
    let resources = match bd.drm.resource_handles() {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!("rescan: resource_handles failed: {e}");
            drop(bd);
            if !removed_outputs.is_empty() {
                state.arrange_all();
                state.request_repaint();
            }
            return;
        }
    };

    let mut current_used = used_crtcs.clone();
    let mut new_outputs: Vec<(crtc::Handle, OutputDevice)> = Vec::new();
    for conn_handle in resources.connectors() {
        if bd.outputs.values().any(|od| od.connector == *conn_handle) {
            continue;
        }
        let Ok(conn_info) = bd.drm.get_connector(*conn_handle, false) else {
            continue;
        };
        if conn_info.state() != connector::State::Connected {
            continue;
        }
        // Freshly plugged non-desktop connector (VR headset): never
        // drive it as an output — offer it for DRM lease instead.
        if super::helpers::connector_is_non_desktop(bd.drm.device_fd(), *conn_handle) {
            if !bd.non_desktop_connectors.contains(conn_handle) {
                let name = format!(
                    "{}-{}",
                    conn_info.interface().as_str(),
                    conn_info.interface_id()
                );
                tracing::info!(connector = %name, "non-desktop connector plugged; offering for DRM lease");
                bd.non_desktop_connectors.push(*conn_handle);
                if let Some(ls) = state.protocols.drm_lease.as_mut() {
                    ls.add_connector::<MargoState>(
                        *conn_handle,
                        name,
                        "non-desktop connector".to_string(),
                    );
                }
            }
            continue;
        }
        let BackendData {
            drm,
            gbm,
            primary_node,
            renderer_formats,
            ..
        } = &mut *bd;

        if let Some((crtc_h, od)) = setup_connector(
            drm,
            *conn_handle,
            &conn_info,
            &resources,
            &current_used,
            state,
            gbm,
            *primary_node,
            renderer_formats,
        ) {
            current_used.insert(crtc_h);
            new_outputs.push((crtc_h, od));
            added_any = true;
        }
    }

    for (crtc_h, mut od) in new_outputs {
        // Kick the swapchain so the freshly-built compositor schedules a
        // first vblank — otherwise the new monitor stays blank until the
        // global repaint timer happens to tick *and* something on the
        // existing outputs marks itself dirty.
        let elements = build_render_elements(&mut bd.renderer, &od, state);
        match od.compositor.render_frame(
            &mut bd.renderer,
            &elements,
            [0.1, 0.1, 0.1, 1.0],
            FrameFlags::DEFAULT,
        ) {
            Err(e) => {
                tracing::warn!(
                    "hotplug initial render failed for {}: {e:?}",
                    od.output.name()
                );
            }
            _ => {
                let _ = od.compositor.queue_frame(());
            }
        }
        bd.outputs.insert(crtc_h, od);
    }
    drop(bd);

    if !removed_outputs.is_empty() || added_any {
        state.arrange_all();
        state.request_repaint();
    }
    state.publish_output_topology();
}

/// Build the `OutputDevice` + associated `MargoMonitor` for a single
/// connected connector. Mirrors the inline init loop so that hotplug
/// goes through exactly the same code path as startup.
pub(super) fn setup_connector(
    drm: &mut DrmDevice,
    conn_handle: connector::Handle,
    conn_info: &connector::Info,
    resources: &smithay::reexports::drm::control::ResourceHandles,
    used_crtcs: &std::collections::HashSet<crtc::Handle>,
    state: &mut MargoState,
    gbm: &GbmDevice<DrmDeviceFd>,
    primary_node: DrmNode,
    renderer_formats: &smithay::backend::allocator::format::FormatSet,
) -> Option<(crtc::Handle, OutputDevice)> {
    let crtc_h = find_crtc(&drm.device_fd().clone(), conn_info, resources, used_crtcs)?;

    let (phys_w, phys_h) = conn_info.size().unwrap_or((0, 0));
    let output_name = format!(
        "{}-{}",
        conn_info.interface().as_str(),
        conn_info.interface_id()
    );

    let rule = state
        .config
        .monitor_rules
        .iter()
        .find(|r| r.name.as_deref().map(|n| n == output_name).unwrap_or(true))
        .cloned();

    let drm_mode = select_drm_mode(conn_info, rule.as_ref())?;
    let mut wl_mode = OutputMode::from(drm_mode);

    let scale = rule.as_ref().map(|r| r.scale).unwrap_or(1.0);
    let transform = smithay_transform(rule.as_ref().map(|r| r.transform).unwrap_or(0));

    let position = if let Some(r) = &rule {
        if r.x != i32::MAX && r.y != i32::MAX {
            (r.x, r.y)
        } else {
            let x_offset = state.space.outputs().fold(0i32, |acc, o| {
                acc + state
                    .space
                    .output_geometry(o)
                    .map(|g| g.size.w)
                    .unwrap_or(0)
            });
            (x_offset, 0)
        }
    } else {
        let x_offset = state.space.outputs().fold(0i32, |acc, o| {
            acc + state
                .space
                .output_geometry(o)
                .map(|g| g.size.w)
                .unwrap_or(0)
        });
        (x_offset, 0)
    };

    info!(
        output = %output_name,
        width = wl_mode.size.w,
        height = wl_mode.size.h,
        refresh_hz = wl_mode.refresh / 1000,
        pos_x = position.0,
        pos_y = position.1,
        scale = scale,
        "hotplug add",
    );

    let output = Output::new(
        output_name.clone(),
        PhysicalProperties {
            size: (phys_w as i32, phys_h as i32).into(),
            subpixel: Subpixel::Unknown,
            make: "Unknown".into(),
            model: "Unknown".into(),
            serial_number: "Unknown".into(),
        },
    );
    state.advertise_output(&output);
    output.change_current_state(
        Some(wl_mode),
        Some(transform),
        Some(smithay::output::Scale::Fractional(scale as f64)),
        Some(position.into()),
    );
    super::mode::advertise_connector_modes(&output, conn_info.modes(), wl_mode);
    state.space.map_output(&output, position);

    let created = drm
        .create_surface(crtc_h, drm_mode, &[conn_handle])
        .or_else(|e| {
            // A `custom:1` mode the driver won't take: fall back to the
            // advertised mode the rule would otherwise pick.
            let Some(fallback) = super::mode::fallback_for_custom(conn_info, rule.as_ref()) else {
                return Err(e);
            };
            warn!("custom mode for {output_name} rejected ({e}); using an advertised mode");
            let surface = drm.create_surface(crtc_h, fallback, &[conn_handle])?;
            wl_mode = OutputMode::from(fallback);
            output.change_current_state(Some(wl_mode), None, None, None);
            Ok(surface)
        });
    let drm_surface = match created {
        Ok(s) => s,
        Err(e) => {
            warn!("hotplug create_surface for {output_name}: {e}");
            return None;
        }
    };

    // RENDERING | SCANOUT — the SCANOUT flag is what lets the GBM buffer be used
    // as a direct DRM scanout framebuffer. The boot path (mod.rs) sets both; this
    // hotplug path was missing SCANOUT, so `DrmCompositor::new` failed its
    // framebuffer export with EINVAL ("Failed to add framebuffer") and a
    // re-plugged external monitor stayed dark.
    let allocator = GbmAllocator::new(
        gbm.clone(),
        GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT,
    );
    let exporter = GbmFramebufferExporter::new(gbm.clone(), primary_node.into());
    let color_formats = super::helpers::scanout_formats(&*drm, conn_handle, rule.as_ref());
    // Use device-reported cursor plane size (matches the startup path).
    let cursor_size = {
        let s = drm.cursor_size();
        if s.w == 0 || s.h == 0 {
            (64u32, 64u32).into()
        } else {
            s
        }
    };
    let compositor = match DrmCompositor::new(
        &output,
        drm_surface,
        None,
        allocator,
        exporter,
        color_formats.iter().copied(),
        renderer_formats.clone(),
        cursor_size,
        Some(gbm.clone()),
    ) {
        Ok(c) => c,
        Err(e) => {
            warn!("hotplug DrmCompositor::new for {output_name}: {e:?}");
            return None;
        }
    };
    let vrr_support = super::frame::vrr_support(&compositor, conn_handle, &output_name);

    // Layout-space rect: the final mode (after any custom-mode fallback)
    // with the rule's transform and scale applied, as the Space sees it.
    let monitor_area = crate::state::logical_output_rect(&output, position.0, position.1);
    let mut pertag = crate::layout::Pertag::new(
        state.default_layout(),
        state.config.default_mfact,
        state.config.default_nmaster,
    );
    pertag.seed_taglayouts(&state.config.taglayouts);
    state.monitors.push(crate::state::MargoMonitor {
        name: output_name.clone(),
        output: output.clone(),
        monitor_area,
        work_area: monitor_area,
        seltags: 0,
        tagset: [1, 1],
        gappih: state.config.gappih as i32,
        gappiv: state.config.gappiv as i32,
        gappoh: state.config.gappoh as i32,
        gappov: state.config.gappov as i32,
        pertag,
        selected: None,
        prev_selected: None,
        is_overview: false,
        overview_backup_tagset: 1,
        minimap_visible: false,
        enabled: true,
        gamma_size: 0,
        focus_history: std::collections::VecDeque::new(),
        visible_clients: 0,
        visible_tiled: 0,
        vrr_override: None,
        vrr_capable: false,
        vrr_active: false,
    });
    state.apply_tag_rules_to_monitor(state.monitors.len() - 1);
    // Hotplug-in (live-connector path): keep the shared
    // ipc_outputs snapshot in sync so xdp-gnome's chooser
    // dialog picks up the new monitor without a margo restart.
    state.refresh_ipc_outputs();

    let mut gamma_props = GammaProps::discover(drm, crtc_h);
    if let Some(gamma) = gamma_props.as_mut() {
        if let Err(err) = gamma.set_gamma(drm, None) {
            tracing::debug!("couldn't reset gamma on {output_name}: {err:?}");
        }
    }
    let gamma_size = gamma_props
        .as_ref()
        .and_then(|g| g.gamma_size(drm))
        .unwrap_or(0);
    let mon_idx = state.monitors.len() - 1;
    state.monitors[mon_idx].gamma_size = gamma_size;
    state.monitors[mon_idx].vrr_capable =
        vrr_support != smithay::backend::drm::VrrSupport::NotSupported;

    Some((
        crtc_h,
        OutputDevice {
            output_name: output.name(),
            last_element_count: Default::default(),
            output,
            compositor,
            render_count: 0,
            queued_count: 0,
            empty_count: 0,
            queue_error_count: 0,
            render_error_count: 0,
            render_failure_streak: 0,
            gamma: gamma_props,
            connector: conn_handle,
            dpms_off: false,
            flip_in_flight: false,
            pending_presentation: Vec::new(),
            vblank_seq: 0,
            vrr_support,
        },
    ))
}

fn migrate_clients_off_output(state: &mut MargoState, removed: &Output) {
    let removed_idx = state.monitors.iter().position(|m| &m.output == removed);
    let Some(removed_idx) = removed_idx else {
        return;
    };

    // Close animations are drawn by monitor index: drop the removed
    // output's (nothing left to draw them on) and shift the rest, or a
    // snapshot would flash on whichever output inherits the index.
    state.closing_clients.retain(|cc| cc.monitor != removed_idx);
    for cc in state.closing_clients.iter_mut() {
        if cc.monitor > removed_idx {
            cc.monitor -= 1;
        }
    }

    let target_idx = state
        .monitors
        .iter()
        .enumerate()
        .find(|(i, _)| *i != removed_idx)
        .map(|(i, _)| i);

    let Some(target_idx) = target_idx else {
        return;
    };

    let target_tagset = state.monitors[target_idx].current_tagset();
    let target_name = state.monitors[target_idx].name.clone();

    let target_after = if target_idx > removed_idx {
        target_idx - 1
    } else {
        target_idx
    };

    let mut migrated = 0;
    for client in state.clients.iter_mut() {
        if client.monitor == removed_idx {
            client.monitor = target_after;
            if client.tags & target_tagset == 0 {
                client.tags |= target_tagset;
            }
            migrated += 1;
        } else if client.monitor > removed_idx {
            client.monitor -= 1;
        }
    }
    if migrated > 0 {
        tracing::info!(
            migrated = migrated,
            from = %removed.name(),
            to = %target_name,
            "migrated clients off removed output",
        );
    }
}
