//! Testing of the `easy_wrapper!` macro.

#![allow(clippy::multiple_bound_locations)]

use event_listener_strategy::{easy_wrapper, EventListenerFuture, Strategy};
use std::{marker::PhantomData, pin::Pin, task::Poll};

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

// Only has to compile: the macro must not rely on any trait or prelude item being in scope.
#[allow(dead_code)]
mod easy_wrapper_hygiene {
    pub struct Inner;

    impl event_listener_strategy::EventListenerFuture for Inner {
        type Output = ();

        fn poll_with_strategy<'a, S: event_listener_strategy::Strategy<'a>>(
            self: core::pin::Pin<&mut Self>,
            _strategy: &mut S,
            _context: &mut S::Context,
        ) -> core::task::Poll<()> {
            core::task::Poll::Ready(())
        }
    }

    #[no_implicit_prelude]
    mod wrapper {
        ::event_listener_strategy::easy_wrapper! {
            pub(crate) struct HygienicWrapper(super::Inner => ());
            #[cfg(all(feature = "std", not(target_family = "wasm")))]
            pub(crate) wait();
        }
    }
}
