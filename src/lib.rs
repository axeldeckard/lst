//! # lst
//!
//! Adds the ability to use Rust's resizeable arrays under the `Lst` name.
//! Because `Vec` is objectively stupid

/// Allows usage of `Lst<T>` instead of `Vec<T>`
pub type Lst<T> = Vec<T>;

/// Allows usage of `lst!` instead of `vec!`
#[macro_export]
macro_rules! lst {
   ($($element:expr),*) => {
      vec![$($element), *]
   };
}