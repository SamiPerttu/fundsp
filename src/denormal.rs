//! Denormal prevention.

#[cfg(all(target_arch = "x86_64", target_feature = "sse"))]
#[allow(deprecated)]
use core::arch::x86_64::{_mm_getcsr, _mm_setcsr};

#[cfg(all(target_arch = "x86", target_feature = "sse"))]
#[allow(deprecated)]
use core::arch::x86::{_mm_getcsr, _mm_setcsr};

/// Flush-to-zero and denormals-are-zero bits of the x86 MXCSR register.
#[cfg(all(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature = "sse"
))]
const FTZ_DAZ: u32 = 0x8040;

/// Exception status flags of the MXCSR register, which are left as they are on restore.
#[cfg(all(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature = "sse"
))]
const STATUS_FLAGS: u32 = 0x3f;

/// Attempt to set processor flags to prevent denormals.
/// The flags stay set on the calling thread; see [`DenormalGuard`] for a scoped version.
#[inline]
pub fn prevent_denormals() {
    #[cfg(all(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature = "sse"
    ))]
    // Treat denormals as zero while enabling all interrupt masks.
    #[allow(deprecated)]
    unsafe {
        _mm_setcsr(0x9fc0)
    };
}

/// Flushes denormals to zero on the calling thread until dropped,
/// then restores the previous floating point state.
pub struct DenormalGuard {
    #[cfg(all(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature = "sse"
    ))]
    csr: u32,
}

impl DenormalGuard {
    #[inline]
    pub fn new() -> Self {
        #[cfg(all(
            any(target_arch = "x86", target_arch = "x86_64"),
            target_feature = "sse"
        ))]
        #[allow(deprecated)]
        {
            let csr = unsafe { _mm_getcsr() };
            if csr & FTZ_DAZ != FTZ_DAZ {
                unsafe { _mm_setcsr(csr | FTZ_DAZ) };
            }
            Self { csr }
        }
        #[cfg(not(all(
            any(target_arch = "x86", target_arch = "x86_64"),
            target_feature = "sse"
        )))]
        Self {}
    }
}

impl Default for DenormalGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for DenormalGuard {
    #[inline]
    fn drop(&mut self) {
        #[cfg(all(
            any(target_arch = "x86", target_arch = "x86_64"),
            target_feature = "sse"
        ))]
        #[allow(deprecated)]
        if self.csr & FTZ_DAZ != FTZ_DAZ {
            unsafe { _mm_setcsr((_mm_getcsr() & STATUS_FLAGS) | (self.csr & !STATUS_FLAGS)) };
        }
    }
}
