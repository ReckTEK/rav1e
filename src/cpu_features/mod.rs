// Copyright (c) 2019-2020, The rav1e contributors. All rights reserved
//
// This source code is subject to the terms of the BSD 2 Clause License and
// the Alliance for Open Media Patent License 1.0. If the BSD 2 Clause License
// was not distributed with this source code in the LICENSE file, you can
// obtain it at www.aomedia.org/license/software. If the Alliance for Open
// Media Patent License 1.0 was not distributed with this source code in the
// PATENTS file, you can obtain it at www.aomedia.org/license/patent.

use std::sync::atomic::{AtomicU8, Ordering};

/// The highest instruction-set level the encoder may use, as the index of a `CpuFeatureLevel`; `u8::MAX` means no limit.
static LEVEL_CAP: AtomicU8 = AtomicU8::new(u8::MAX);

/// Holds every encoder started from now on to this level or a lower one (`CpuFeatureLevel::RUST` is the portable code).
/// The setting is for the whole process and meant for tests and for finding a fault: the file written does not depend on it.
/// It replaces the `RAV1E_CPU_TARGET` environment variable, which this fork no longer reads.
pub fn set_cpu_level_cap(level: CpuFeatureLevel) {
  LEVEL_CAP.store(level as u8, Ordering::SeqCst);
}

/// Lifts the limit of [`set_cpu_level_cap`].
pub fn clear_cpu_level_cap() {
  LEVEL_CAP.store(u8::MAX, Ordering::SeqCst);
}

/// The level of the cap as an index into the levels, or `usize::MAX` when there is none.
#[cfg(any(nasm_x86_64, asm_neon))]
fn level_cap_index() -> usize {
  match LEVEL_CAP.load(Ordering::SeqCst) {
    u8::MAX => usize::MAX,
    index => usize::from(index),
  }
}

cfg_if::cfg_if! {
  if #[cfg(nasm_x86_64)] {
    #[macro_use]
    mod x86;
    pub use x86::*;
  } else if #[cfg(asm_neon)] {
    #[macro_use]
    mod aarch64;
    pub use aarch64::*;
  } else {
    mod rust;
    pub use rust::*;
  }
}
