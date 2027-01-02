use std::{
    marker::PhantomData,
    mem::{DropGuard, ManuallyDrop},
    ptr::NonNull,
    sync::atomic::{self, AtomicUsize, Ordering},
};

const MAX_REF_COUNT: usize = (isize::MAX) as usize;

#[repr(C)]
pub struct FfiArc<T: 'static> {
    ptr: NonNull<FfiArcInner<T>>,
    phantom: PhantomData<FfiArcInner<T>>,
}

impl<T> FfiArc<T> {
    pub fn new(data: T) -> Self {
        let r#box = Box::new(FfiArcInner {
            ref_count: AtomicUsize::new(1),
            data,
        });
        Self {
            ptr: NonNull::from_mut(Box::leak(r#box)),
            phantom: PhantomData,
        }
    }

    // SAFETY: The caller must ensure that the strong count is decremented appropriately later.
    unsafe fn increment_count(&self) {
        // SAFETY: Assumes the RC is valid.
        let inner = unsafe { self.ptr.as_ref() };

        // This uses the same logic as Arc's Clone implementation.
        let old_ref_count = inner.ref_count.fetch_add(1, Ordering::Relaxed);
        if old_ref_count > MAX_REF_COUNT {
            panic!("Max ref count exceeded for FfiRc");
        }
    }
}

impl<T> Clone for FfiArc<T> {
    fn clone(&self) -> Self {
        // SAFETY: The Drop impl of the returned Self ensures the count is decremented appropriately.
        unsafe { self.increment_count() }
        Self {
            ptr: self.ptr.clone(),
            phantom: PhantomData,
        }
    }
}

impl<T> Drop for FfiArc<T> {
    fn drop(&mut self) {
        let inner = unsafe { self.ptr.as_mut() };
        // This uses the same logic as Arc's Drop implementation.
        if inner.ref_count.fetch_sub(1, Ordering::Release) != 1 {
            return;
        }
        // NOTE: This may give false positives for the thread sanitizer.
        //       See `macro_rules! acquire` in std src/alloc/rcs/arc.rs
        atomic::fence(Ordering::Acquire);

        // Unlike Arc, there is no Weak equivalent for FfiArc,
        // so the memory can also be freed immediately.
        // Use a drop guard so that the memory is still freed in case
        // the inner.data Drop implementation panics.
        let _guard = DropGuard::new(self.ptr, |ptr| unsafe {
            let _ = Box::from_non_null(ptr);
        });
        unsafe {
            std::ptr::drop_in_place(&mut inner.data);
        }
    }
}

impl<T> std::ops::Deref for FfiArc<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // SAFETY: Assumes the RC is valid.
        unsafe { &self.ptr.as_ref().data }
    }
}

impl<T> std::ops::DerefMut for FfiArc<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: Assumes the RC is valid.
        unsafe { &mut self.ptr.as_mut().data }
    }
}

struct FfiArcInner<T> {
    ref_count: AtomicUsize,
    data: T,
}

#[unsafe(no_mangle)]
pub extern "C" fn ffi_arc_increment_count(arc: ManuallyDrop<FfiArc<()>>) {
    unsafe { arc.increment_count() }
}
