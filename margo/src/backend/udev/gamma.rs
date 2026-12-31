//! DRM gamma: per-CRTC gamma properties (atomic GAMMA_LUT or the legacy
//! ioctl), the non-blocking commit flags and the unchanged-ramp check.

use std::{num::NonZeroU64, os::unix::io::AsFd};

use anyhow::{Context, Result};
use smithay::{
    backend::drm::DrmDevice,
    reexports::drm::control::{
        AtomicCommitFlags, Device as DrmDeviceTrait, atomic::AtomicModeReq, crtc, property,
    },
};

/// Atomic gamma updates must never wait for a vblank on the event-loop
/// thread. With `event` the kernel reports the vblank that latched the
/// ramp. Legacy drivers have no atomic ioctl and retain SETPROPERTY.
fn gamma_commit_flags(atomic: bool, event: bool) -> Option<AtomicCommitFlags> {
    let mut flags = AtomicCommitFlags::NONBLOCK;
    flags.set(AtomicCommitFlags::PAGE_FLIP_EVENT, event);
    atomic.then_some(flags)
}

/// What became of a ramp handed to [`GammaProps::set_gamma`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::backend) enum GammaCommit {
    /// It is what the CRTC has already: nothing was committed.
    Unchanged,
    /// Accepted, and no event will tell when it is on the screen.
    Applied,
    /// Accepted. The CRTC takes no other commit until the vblank that
    /// latches it, which arrives as `DrmEvent::VBlank`.
    InFlight,
}

#[cfg(test)]
mod gamma_commit_tests {
    #[test]
    fn atomic_gamma_commits_are_nonblocking_and_ask_for_the_vblank() {
        use super::{AtomicCommitFlags as F, gamma_commit_flags};
        assert_eq!(
            gamma_commit_flags(true, true),
            Some(F::NONBLOCK | F::PAGE_FLIP_EVENT)
        );
        // A CRTC that is off has no vblank to report.
        assert_eq!(gamma_commit_flags(true, false), Some(F::NONBLOCK));
        assert_eq!(gamma_commit_flags(false, true), None);
    }
}

// ── DRM gamma properties ──────────────────────────────────────────────────────
//
// Adapted from niri's `src/backend/tty.rs` GammaProps.

pub(in crate::backend) struct GammaProps {
    crtc: crtc::Handle,
    gamma_lut: property::Handle,
    gamma_lut_size: property::Handle,
    /// Currently-active LUT blob id, so we can free it when replacing.
    previous_blob: Option<NonZeroU64>,
    /// The ramp last committed (`Some(None)` = identity), `None` while
    /// unknown. Lets `set_gamma` skip a commit that would change nothing.
    applied: Option<Option<Vec<u16>>>,
    /// When the last GAMMA_LUT commit went in (rate limit, see
    /// `frame::GAMMA_MIN_INTERVAL`).
    pub(in crate::backend) last_commit: Option<std::time::Instant>,
    /// Deadline of the armed wake-up for a rate-limited ramp, if any.
    pub(in crate::backend) wake_at: Option<std::time::Instant>,
}

impl GammaProps {
    pub(in crate::backend) fn discover(device: &DrmDevice, crtc: crtc::Handle) -> Option<Self> {
        let props = device.get_properties(crtc).ok()?;
        let mut gamma_lut = None;
        let mut gamma_lut_size = None;
        for (prop, _) in props {
            let Ok(info) = device.get_property(prop) else {
                continue;
            };
            let Ok(name) = info.name().to_str() else {
                continue;
            };
            match name {
                "GAMMA_LUT" => {
                    if matches!(info.value_type(), property::ValueType::Blob) {
                        gamma_lut = Some(prop);
                    }
                }
                "GAMMA_LUT_SIZE" => {
                    if matches!(info.value_type(), property::ValueType::UnsignedRange(_, _)) {
                        gamma_lut_size = Some(prop);
                    }
                }
                _ => (),
            }
        }
        Some(Self {
            crtc,
            gamma_lut: gamma_lut?,
            gamma_lut_size: gamma_lut_size?,
            previous_blob: None,
            applied: None,
            last_commit: None,
            wake_at: None,
        })
    }

    pub(in crate::backend) fn gamma_size(&self, device: &DrmDevice) -> Option<u32> {
        let props = device.get_properties(self.crtc).ok()?;
        for (prop, value) in props {
            if prop == self.gamma_lut_size {
                // value is the raw u64 property value.
                return Some(value as u32);
            }
        }
        None
    }

    /// Forget what was committed and return it, so the next `set_gamma`
    /// commits even an unchanged ramp. Used when another DRM master may
    /// have changed the LUT (a VT switch).
    pub(in crate::backend) fn forget_applied(&mut self) -> Option<Option<Vec<u16>>> {
        self.applied.take()
    }

    /// Apply a gamma ramp (R, G, B planes concatenated, each `gamma_size`
    /// u16 entries). Pass `None` to clear/restore the default identity LUT.
    ///
    /// Atomic drivers use a NONBLOCK commit: the event loop never waits for
    /// the LUT to latch. `lit` says that the CRTC is scanning out; the
    /// kernel is then asked for the vblank that latches the ramp
    /// ([`GammaCommit::InFlight`]), and whoever drives the output must hold
    /// its frames back until that event. Legacy drivers keep the property
    /// write. An unchanged ramp is skipped.
    pub(in crate::backend) fn set_gamma(
        &mut self,
        device: &DrmDevice,
        gamma: Option<&[u16]>,
        lit: bool,
    ) -> Result<GammaCommit> {
        if gamma_unchanged(self.applied.as_ref(), gamma) {
            return Ok(GammaCommit::Unchanged);
        }
        // Unknown until the commit below succeeds.
        self.applied = None;
        #[allow(non_camel_case_types)]
        #[repr(C)]
        #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
        struct drm_color_lut {
            red: u16,
            green: u16,
            blue: u16,
            reserved: u16,
        }

        let blob_id: Option<NonZeroU64> = if let Some(gamma) = gamma {
            let n = self.gamma_size(device).context("gamma_size unreadable")? as usize;
            anyhow::ensure!(
                gamma.len() == n * 3,
                "wrong gamma length: got {}, expected {}",
                gamma.len(),
                n * 3
            );
            // wlr-gamma-control orders the ramp as R, G, B planes (per niri's
            // observation; some implementations swap G/B but this matches what
            // sunsetr / gammastep send).
            let (red, rest) = gamma.split_at(n);
            let (green, blue) = rest.split_at(n);
            let mut data: Vec<drm_color_lut> = red
                .iter()
                .zip(green.iter())
                .zip(blue.iter())
                .map(|((&r, &g), &b)| drm_color_lut {
                    red: r,
                    green: g,
                    blue: b,
                    reserved: 0,
                })
                .collect();
            let bytes = bytemuck::cast_slice_mut::<drm_color_lut, u8>(&mut data);
            let blob = drm_ffi::mode::create_property_blob(device.as_fd(), bytes)
                .map_err(|e| anyhow::anyhow!("create_property_blob: {e}"))?;
            NonZeroU64::new(u64::from(blob.blob_id))
        } else {
            None
        };

        let blob_value = blob_id.map(NonZeroU64::get).unwrap_or(0);
        let raw: property::RawValue = property::Value::Blob(blob_value).into();
        let submit = |event: bool| {
            let Some(flags) = gamma_commit_flags(device.is_atomic(), event) else {
                device.set_property(self.crtc, self.gamma_lut, raw)?;
                return Ok(GammaCommit::Applied);
            };
            let mut request = AtomicModeReq::new();
            request.add_property(self.crtc, self.gamma_lut, property::Value::Blob(blob_value));
            device.atomic_commit(flags, request)?;
            Ok(if event {
                GammaCommit::InFlight
            } else {
                GammaCommit::Applied
            })
        };
        let commit = submit(lit).or_else(|e: std::io::Error| {
            // The kernel refuses the event when the CRTC is off after all.
            // The ramp itself is fine.
            if lit && e.kind() == std::io::ErrorKind::InvalidInput {
                submit(false)
            } else {
                Err(e)
            }
        });
        let commit = match commit {
            Ok(commit) => commit,
            Err(e) => {
                // The blob created above was never attached: free it, or
                // every failed (retried) commit would leak one.
                if let Some(blob) = blob_id {
                    let _ = device.destroy_property_blob(blob.get());
                }
                return Err(anyhow::Error::new(e).context("set GAMMA_LUT property"));
            }
        };
        self.last_commit = Some(std::time::Instant::now());

        if let Some(old) = std::mem::replace(&mut self.previous_blob, blob_id) {
            let _ = device.destroy_property_blob(old.get());
        }
        self.applied = Some(gamma.map(<[u16]>::to_vec));
        Ok(commit)
    }
}

/// Whether committing `new` would leave GAMMA_LUT as it is. `applied` is the
/// last ramp committed (`Some(None)` = the identity), `None` when unknown.
fn gamma_unchanged(applied: Option<&Option<Vec<u16>>>, new: Option<&[u16]>) -> bool {
    applied.is_some_and(|applied| applied.as_deref() == new)
}

#[cfg(test)]
mod tests {
    use super::gamma_unchanged;

    #[test]
    fn the_same_ramp_is_not_committed_twice() {
        let ramp = vec![1u16, 2, 3];
        assert!(gamma_unchanged(Some(&Some(ramp.clone())), Some(&ramp)));
        assert!(gamma_unchanged(Some(&None), None));
    }

    #[test]
    fn a_different_or_unknown_ramp_is_committed() {
        let ramp = vec![1u16, 2, 3];
        assert!(!gamma_unchanged(
            Some(&Some(ramp.clone())),
            Some(&[1, 2, 4])
        ));
        assert!(!gamma_unchanged(Some(&Some(ramp.clone())), None));
        assert!(!gamma_unchanged(Some(&None), Some(&ramp)));
        // Nothing known about the CRTC (startup, after a VT switch).
        assert!(!gamma_unchanged(None, None));
        assert!(!gamma_unchanged(None, Some(&ramp)));
    }
}
