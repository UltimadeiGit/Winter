//! How much of the stack is left, so that endless recursion can be stopped in time.

/// Enough for whatever happens between one look at the stack and the next.
const RESERVE: usize = 128 << 10;

thread_local! {
    /// The place below which there is too little left.
    static LOW: usize = {
        let [end, start] = bounds();
        end + RESERVE.min((start - end) / 4)
    };
}

/// Whether it is time to give up. Stacks grow downwards.
pub(crate) fn is_low() -> bool {
    let here = 0u8;
    (&raw const here).addr() < LOW.with(|low| *low)
}

/// Where this thread's stack ends and starts. Threads differ too much in this for
/// a guess: a game's own has 1 MiB (8 on most Linux systems), a job's has 64.
#[cfg(windows)]
fn bounds() -> [usize; 2] {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        safe fn GetCurrentThreadStackLimits(end: &mut usize, start: &mut usize);
    }
    let [mut end, mut start] = [0; 2];
    GetCurrentThreadStackLimits(&mut end, &mut start);
    [end, start]
}

/// The same for Linux. If it cannot say, nothing is stopped.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn bounds() -> [usize; 2] {
    let mut about = std::mem::MaybeUninit::<libc::pthread_attr_t>::uninit();
    let (mut end, mut size) = (std::ptr::null_mut(), 0);
    // SAFETY: `about` is only read, and only destroyed, once the first call has filled it in.
    let found = unsafe {
        if libc::pthread_getattr_np(libc::pthread_self(), about.as_mut_ptr()) != 0 {
            return [0; 2];
        }
        let found = libc::pthread_attr_getstack(about.as_ptr(), &mut end, &mut size);
        libc::pthread_attr_destroy(about.as_mut_ptr());
        found
    };
    if found != 0 {
        return [0; 2];
    }
    [end.addr(), end.addr() + size]
}

/// Other systems are not asked yet, so nothing is stopped there.
#[cfg(not(any(windows, all(target_os = "linux", target_env = "gnu"))))]
fn bounds() -> [usize; 2] {
    [0; 2]
}
