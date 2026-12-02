//! Testing of the `easy_wrapper!` macro.

#![allow(clippy::multiple_bound_locations)]

use event_listener_strategy::{easy_wrapper, EventListenerFuture, NonBlocking, Strategy};
use std::{
    future::Future,
    marker::PhantomData,
    pin::Pin,
    task::{Context, Poll, RawWaker, RawWakerVTable, Waker},
};

#[cfg(target_family = "wasm")]
use wasm_bindgen_test::wasm_bindgen_test as test;

#[test]
fn easy_wrapper_generics() {
    // Easy case.
    struct MyStrategy;

    impl EventListenerFuture for MyStrategy {
        type Output = ();

        fn poll_with_strategy<'a, S: Strategy<'a>>(
            self: Pin<&mut Self>,
            _strategy: &mut S,
            _context: &mut S::Context,
        ) -> Poll<Self::Output> {
            Poll::Ready(())
        }
    }

    easy_wrapper! {
        struct MyEasyWrapper(MyStrategy => ());
        #[cfg(all(feature = "std", not(target_family = "wasm")))]
        wait();
    }

    #[cfg(all(feature = "std", not(target_family = "wasm")))]
    MyEasyWrapper::_new(MyStrategy).wait();

    // Medium case with generics.
    struct MyStrategy2<T> {
        _marker: PhantomData<T>,
    }

    impl<T> EventListenerFuture for MyStrategy2<T> {
        type Output = T;

        fn poll_with_strategy<'a, S: Strategy<'a>>(
            self: Pin<&mut Self>,
            _strategy: &mut S,
            _context: &mut S::Context,
        ) -> Poll<Self::Output> {
            unreachable!()
        }
    }

    easy_wrapper! {
        struct MyEasyWrapper2<T = u8>(MyStrategy2<T> => T);
        #[cfg(all(feature = "std", not(target_family = "wasm")))]
        wait();
    }

    let _: MyEasyWrapper2 = MyEasyWrapper2::_new(MyStrategy2 {
        _marker: PhantomData::<u8>,
    });

    // Medium mode with lifetime.
    struct MyStrategylt<'a> {
        _marker: PhantomData<&'a ()>,
    }

    impl<'a> EventListenerFuture for MyStrategylt<'a> {
        type Output = &'a ();

        fn poll_with_strategy<'b, S: Strategy<'b>>(
            self: Pin<&mut Self>,
            _strategy: &mut S,
            _context: &mut S::Context,
        ) -> Poll<Self::Output> {
            unreachable!()
        }
    }

    easy_wrapper! {
        struct MyEasyWrapperlt<'a>(MyStrategylt<'a> => &'a ());
        #[cfg(all(feature = "std", not(target_family = "wasm")))]
        wait();
    }

    // Hard mode with generic bounds.
    struct MyStrategy3<'a, T: ?Sized>
    where
        T: 'a,
    {
        _marker: PhantomData<&'a T>,
    }

    impl<'a, T: ?Sized> EventListenerFuture for MyStrategy3<'a, T>
    where
        T: 'a,
    {
        type Output = &'a T;

        fn poll_with_strategy<'b, S: Strategy<'b>>(
            self: Pin<&mut Self>,
            _strategy: &mut S,
            _context: &mut S::Context,
        ) -> Poll<Self::Output> {
            unreachable!()
        }
    }

    easy_wrapper! {
        struct MyEasyWrapper3<'a, T: ?Sized>(MyStrategy3<'a, T> => &'a T) where T: 'a;
        #[cfg(all(feature = "std", not(target_family = "wasm")))]
        wait();
    }
}

#[test]
fn easy_wrapper_hygiene() {
    mod scope {
        mod inner {
            use event_listener_strategy::{EventListenerFuture, Strategy};
            use std::{pin::Pin, task::Poll};

            pub(super) struct Inner(pub(super) usize);

            impl EventListenerFuture for Inner {
                type Output = usize;

                fn poll_with_strategy<'a, S: Strategy<'a>>(
                    self: Pin<&mut Self>,
                    _strategy: &mut S,
                    _context: &mut S::Context,
                ) -> Poll<Self::Output> {
                    Poll::Ready(self.0)
                }
            }
        }

        #[no_implicit_prelude]
        pub(super) mod wrapper {
            #[allow(dead_code)]
            trait EventListenerFuture {
                fn wait(self);
            }

            ::event_listener_strategy::easy_wrapper! {
                pub(crate) struct HygienicWrapper(super::inner::Inner => usize);
                #[cfg(all(feature = "std", not(target_family = "wasm")))]
                pub(crate) wait();
            }

            impl HygienicWrapper {
                pub(crate) fn new(value: usize) -> Self {
                    Self::_new(super::inner::Inner(value))
                }
            }
        }
    }

    fn noop_waker() -> Waker {
        unsafe fn clone(_: *const ()) -> RawWaker {
            RAW
        }
        unsafe fn noop(_: *const ()) {}
        const VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
        const RAW: RawWaker = RawWaker::new(std::ptr::null(), &VTABLE);
        unsafe { Waker::from_raw(RAW) }
    }

    #[cfg(all(feature = "std", not(target_family = "wasm")))]
    assert_eq!(scope::wrapper::HygienicWrapper::new(7).wait(), 7);

    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);

    let mut fut = scope::wrapper::HygienicWrapper::new(11);
    assert_eq!(
        Pin::new(&mut fut).poll_with_strategy(&mut NonBlocking::default(), &mut cx),
        Poll::Ready(11),
    );

    let mut fut = scope::wrapper::HygienicWrapper::new(42);
    assert_eq!(Future::poll(Pin::new(&mut fut), &mut cx), Poll::Ready(42));
}
