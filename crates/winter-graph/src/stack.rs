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
/// a guess: a game's own has 1 MiB, a job's has 64.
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

/// Other systems are not asked yet, so nothing is stopped there.
#[cfg(not(windows))]
fn bounds() -> [usize; 2] {
    [0; 2]
}
