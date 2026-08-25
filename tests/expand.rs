#![allow(unused)]
use maybe_const::maybe_const;

#[maybe_const]
const fn plain() {}

#[maybe_const]
pub const fn public() {}

#[maybe_const]
pub(crate) const fn public_crate() {}

#[maybe_const]
#[doc = ""]
#[inline]
const fn with_attribute() {}

#[maybe_const]
const unsafe fn unsafe_fn() {}

#[maybe_const]
const async fn async_fn() {}

#[maybe_const]
const extern "Rust" fn extern_rust() {}
