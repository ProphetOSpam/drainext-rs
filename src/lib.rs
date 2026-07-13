//! Extension for collections that Drain
//! 
//! Exposes the trait [DrainExt], which adds more drain methods to collections

#[cfg(test)]
mod tests;

use std::{ops::RangeBounds, vec::Drain};

/// A wrapper struct for a drain and an element
/// 
/// This is only necessary to ensure that the element is not accessed after the drain is dropped, as the
/// pointer may become invalid when the Vec is shrunk.
/// 
/// See [get](Self::get) for use
/// 
/// You probably want to put this into its own scope if you want to continue using the vec after this.
/// This is because having a custom [Drop] implementation causes `drop(&mut self)` to be
/// called at the end of the scope, effectively keeping it alive for the entire rest of the scope. Regular
/// drains does this too, but you don't see it become an issue as often because usually the drain is moved
/// into methods like [Vec::extend] or consumed in an iterator.
/// 
/// Usually rust has NLL (non-lexical lifetimes) to alleviate this, but implementing a custom drop disregards it. 
pub struct DrainAndElem<'a, T> {
    pub(crate) drain: Drain<'a, T>,
    pub(crate) elem: &'a mut T,
}

impl<'a, T> DrainAndElem<'a, T> {
	/// Gets the reference and the drain at the same time
    pub fn get(&mut self) -> (&mut Drain<'a, T>, &mut T) {
        (&mut self.drain, self.elem)
    }
}

/// Helpful drain methods
pub trait DrainExt<T> {
    /// Mutably borrow an element and drain at the same time. 
    /// 
    /// Useful for folding portions of a collection onto itself
    ///
    /// Panics if `range` is out of bounds or `idx` is invalid. `idx` cannot be within `range`
	/// 
	/// See [DrainAndElem]
    fn drain_and_elem(
        &mut self,
        idx: usize,
        range: impl RangeBounds<usize>,
    ) -> DrainAndElem<'_, T>;
}

impl<T> DrainExt<T> for Vec<T> {
    fn drain_and_elem(
        &mut self,
        idx: usize,
        range: impl RangeBounds<usize>,
    ) -> DrainAndElem<'_, T> {
        assert!(
            !range.contains(&idx),
            "Tried to use an index that was in the drain range"
        );

        // SAFETY: `elem` is valid as long as the drain lives
        // DrainAndElem ensures that `elem` is invalid after the drain is dropped
        unsafe {
            let elem = &mut *self.as_mut_ptr().add(idx);
            let drain = self.drain(range);

            DrainAndElem {
                drain,
                elem
            }
        }
    }
}