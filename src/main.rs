#![allow(unused)]

fn my_timeout<T>(
    timer: impl std::future::Future,
    proc:  impl std::future::Future<Output = T>
) -> impl std::future::Future<Output = Option<T>> {
    return Timeout { proc, timer };
    
    use std::task::Poll;
    use std::pin::Pin;

    struct Timeout<Timer, Proc> { timer: Timer, proc: Proc }

    impl<Timer, Proc, T> Future for Timeout<Timer, Proc>
    where
        Timer: std::future::Future,
        Proc:  std::future::Future<Output = T>,
    {
        type Output = Option<T>;

        #[inline]
        fn poll(self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> Poll<Self::Output> {
            let Timeout { timer, proc } = unsafe {self.get_unchecked_mut()};
            match unsafe {Pin::new_unchecked(proc)}.poll(cx) {
                Poll::Ready(t) => Poll::Ready(Some(t)),
                Poll::Pending  => unsafe {Pin::new_unchecked(timer)}.poll(cx).map(|_| None)
            }
        }
    }
}

async fn test() {
    macro_rules! sleep {
        ($duration:expr) => {async {
            #[cfg(feature = "compio")]
            compio::time::sleep($duration).await;
            #[cfg(feature = "monoio")]
            monoio::time::sleep($duration).await;
        }};
    }
    
    macro_rules! timeout {
        ($duration:expr, $future:expr) => {async {
            #[cfg(feature = "compio")]
            return compio::time::timeout($duration, $future).await.ok();
            #[cfg(feature = "monoio")]
            return monoio::time::timeout($duration, $future).await.ok();  
        }};
    }
    
    async fn heavy_task(duration: std::time::Duration) -> &'static str {
        sleep!(duration).await;
        "done"
    }
    
    for _ in 0..100 {
        let x = timeout!(
            std::time::Duration::from_secs(2),
            heavy_task(std::time::Duration::from_secs(3))
        ).await;
        
        let y = my_timeout(
            sleep!(std::time::Duration::from_secs(2)),
            heavy_task(std::time::Duration::from_secs(3))
        ).await;
        
        println!("{x:?}, {y:?}");
    }
}

fn main() {
    #[cfg(feature = "compio")]
    compio::runtime::Runtime::new()
        .unwrap()
        .block_on(test());
    
    #[cfg(feature = "monoio")]
    monoio::RuntimeBuilder::<monoio::FusionDriver>::new()
        .enable_all()
        .build()
        .unwrap()
        .block_on(test());
}
