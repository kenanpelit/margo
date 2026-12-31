//! Integration coverage for `DmabufHandler` + `DrmSyncobjHandler`
//! (W4.2 Phase 4 extracted impl at `state/handlers/dmabuf.rs`).
//!
//! The `linux-dmabuf-v1` global is **only advertised when the
//! udev backend has imported a real DRM node** (the global is
//! created with format set + GBM device, both gated on a real
//! GPU). Same goes for `linux-drm-syncobj-v1` — it stays
//! `Option<DrmSyncobjState>` until the udev backend tests the
//! primary DRM node for `syncobj_eventfd` support.
//!
//! Headless tests therefore cannot drive the bind / import path.
//! The handler's behaviour ends up exercised in real session use
//! (every Firefox / Chromium / GTK app hits dmabuf import). The
//! tests below pin the **negative** invariant: in headless mode
//! these globals must NOT be advertised, otherwise the udev
//! backend's later `dmabuf_state.create_global_with_default_feedback`
//! call would double-register and panic.

use std::{cell::Cell, os::fd::AsFd, rc::Rc, time::Duration};

use smithay::{
    backend::allocator::{Format, Fourcc, Modifier},
    reexports::wayland_protocols::wp::linux_dmabuf::zv1::client::{
        zwp_linux_buffer_params_v1::{Flags, ZwpLinuxBufferParamsV1},
        zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
    },
};
use wayland_client::{delegate_noop, protocol::wl_buffer::WlBuffer};

use super::{
    client::{Client, ClientState},
    fixture::Fixture,
};
use crate::state::{DmabufRenderer, MargoState};

delegate_noop!(ClientState: ignore ZwpLinuxDmabufV1);
delegate_noop!(ClientState: ignore ZwpLinuxBufferParamsV1);

/// A dmabuf in name only: any file will do as long as nobody draws it.
fn create_dmabuf(client: &mut Client) -> WlBuffer {
    let global: ZwpLinuxDmabufV1 = client.bind_global(3);
    let file = tempfile::tempfile().expect("backing file");
    file.set_len(64 * 64 * 4).expect("size the backing file");
    let params = global.create_params(&client.qh, ());
    params.add(file.as_fd(), 0, 0, 64 * 4, 0, 0);
    let format = Fourcc::Xrgb8888 as u32;
    let buffer = params.create_immed(64, 64, format, Flags::empty(), &client.qh, ());
    client.flush();
    buffer
}

/// With the monitors off nothing is drawn, and drawing is what used to let
/// go of the textures of destroyed buffers.
#[test]
fn destroyed_dmabufs_are_cleaned_up_without_a_frame() {
    let mut fx = Fixture::new();
    let state = &mut fx.server.state;
    let format = Format {
        code: Fourcc::Xrgb8888,
        modifier: Modifier::Linear,
    };
    state
        .protocols
        .dmabuf
        .create_global::<MargoState>(&state.display_handle, [format]);
    let (imports, cleanups) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let count = |n: &Rc<Cell<u32>>| {
        let n = n.clone();
        move || n.set(n.get() + 1)
    };
    let imported = count(&imports);
    state.dmabuf_renderer = Some(DmabufRenderer::new(
        move |_| {
            imported();
            true
        },
        count(&cleanups),
    ));
    let settle = |fx: &mut Fixture, id| {
        fx.client(id).flush();
        fx.roundtrip(id);
        std::thread::sleep(Duration::from_millis(20));
        fx.dispatch();
    };

    let id = fx.add_client();
    let buffers = [(); 3].map(|()| create_dmabuf(fx.client(id)));
    let shm = fx.client(id).create_shm_buffer(8, 8);
    shm.destroy();
    settle(&mut fx, id);
    assert_eq!(imports.get(), 3);
    assert_eq!(cleanups.get(), 0, "no dmabuf is gone yet");

    buffers.iter().for_each(WlBuffer::destroy);
    settle(&mut fx, id);
    assert_eq!(cleanups.get(), 1, "one round for all three");

    // The timer is free again.
    let last = create_dmabuf(fx.client(id));
    last.destroy();
    settle(&mut fx, id);
    assert_eq!(cleanups.get(), 2);
}

#[test]
fn dmabuf_global_not_advertised_in_headless_mode() {
    let mut fx = Fixture::new();
    let id = fx.add_client();
    fx.roundtrip(id);
    let names = fx.client(id).global_names();
    assert!(
        !names.iter().any(|n| n == "zwp_linux_dmabuf_v1"),
        "headless mode should NOT advertise dmabuf — udev backend gates it on a real GPU; saw {:?}",
        names,
    );
}

#[test]
fn drm_syncobj_global_not_advertised_in_headless_mode() {
    let mut fx = Fixture::new();
    let id = fx.add_client();
    fx.roundtrip(id);
    let names = fx.client(id).global_names();
    assert!(
        !names.iter().any(|n| n == "wp_linux_drm_syncobj_manager_v1"),
        "headless mode should NOT advertise drm_syncobj — udev backend gates it on a syncobj-capable kernel/driver; saw {:?}",
        names,
    );
}

#[test]
fn dmabuf_state_exists_but_global_is_optional() {
    // The DmabufState struct lives on MargoState (it'd be wired
    // through Display when the udev backend stands the global
    // up). DrmSyncobjState is `Option<>` and starts None. These
    // assertions pin the headless field-shape so a future
    // backend-init refactor doesn't accidentally inline-construct
    // either one.
    let fx = Fixture::new();
    assert!(
        fx.server.state.protocols.drm_syncobj.is_none(),
        "DrmSyncobjState must start None; udev backend stands it up after testing kernel support",
    );
    let _ = &fx.server.state.protocols.dmabuf;
}
