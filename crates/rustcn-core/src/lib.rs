//! RustCN Core — shared utilities for the RustCN component library.
//!
//! Provides the `cn!` class-merging macro (shadcn's `cn()` equivalent)
//! and re-exports `TwClass`/`TwVariant` for variant-based styling.

// Re-export everything from tailwind_fuse so derive macros (TwClass, TwVariant)
// can resolve TailwindMerge, IntoBuilder, IntoTailwindClass, etc.
pub use tailwind_fuse::*;

/// Merge Tailwind CSS classes with conflict resolution.
///
/// This is the Rust equivalent of shadcn's `cn()` utility, which combines
/// `clsx` and `tailwind-merge`. Right-most classes take precedence.
///
/// # Examples
///
/// ```
/// use rustcn_core::cn;
///
/// let class = cn!("px-4 py-2", "p-4");
/// assert_eq!(class, "p-4");
///
/// let class = cn!("bg-primary", "bg-secondary");
/// assert_eq!(class, "bg-secondary");
/// ```
#[macro_export]
macro_rules! cn {
    ($($class:expr),* $(,)?) => {
        $crate::tw_merge!($($class),*)
    };
}
