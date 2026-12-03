#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AstArray<T> {
    pub data: *mut T,
    pub size: usize,
}

impl<T> AstArray<T> {
    /// The elements as a slice. C++ `AstArray` exposes `begin()`/`end()` over
    /// `[data, data + size)`; the arena keeps the backing storage alive.
    ///
    /// # Soundness caveat
    /// This is only sound when `data`/`size` describe a live region, as they do
    /// for arrays the parser allocates in an `Allocator` that is still alive.
    /// The fields are public, so an `AstArray` built by hand with a wrong
    /// `size` or a dangling `data` makes this read out of bounds. Like the rest
    /// of the pointer-based AST, this is a documented Phase 1 contract (see
    /// ROADMAP.md); moving the AST to owned/indexed storage is Phase 2 work.
    pub fn as_slice(&self) -> &[T] {
        if self.data.is_null() {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(self.data, self.size) }
        }
    }

    pub fn iter(&self) -> core::slice::Iter<'_, T> {
        self.as_slice().iter()
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
}

impl<'a, T> IntoIterator for &'a AstArray<T> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// An empty array (`{nullptr, 0}`) for every `T`, mirroring C++ `AstArray<T>{}`.
// Manual (not derived) so it does not require `T: Default`.
impl<T> Default for AstArray<T> {
    fn default() -> Self {
        AstArray {
            data: core::ptr::null_mut(),
            size: 0,
        }
    }
}
