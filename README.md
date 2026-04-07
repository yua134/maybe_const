# MaybeConst

This crate provides a procedural macro attribute `#[maybe_const]` that can be applied to functions. When applied, it removes the `const` qualifier from the function signature, allowing the function to be used in both constant and non-constant contexts.

## Usage
To use the `#[maybe_const]` attribute, add the crate as a dependency in your `Cargo.toml`:

```toml
[dependencies]
maybe_const = "0.1.0"
```

Then, you can apply the `#[maybe_const]` attribute to your functions:

```rust
use maybe_const::maybe_const;
#[cfg_attr(not(target_arch = "wasm32"), maybe_const)]
const fn example() -> i32 {
    42 + 1
}
```

## License
This project is licensed under the MIT or Apache2.0 License. See the [LICENSE-MIT](LICENSE-MIT) or [LICENSE-APACHE](LICENSE-APACHE) files for details.
