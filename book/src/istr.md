# Interned strings

> The `{=istr}` formatting parameter is used for *interned* strings.

Compared to the `{=str}` parameter, which transmits a complete string, `{=istr}` saves bandwidth by sending only a string index.

The `{=istr}` parameter expects an argument with type [`defmt::Str`].
A `Str` value is created using the [`intern!`] macro; the argument to this macro must be a string literal.

``` rust
# extern crate defmt;
let s = "The quick brown fox jumps over the lazy dog";
defmt::info!("{=str}", s);
//                     ^ bandwidth-use = 43 bytes

# use defmt::Str;
let interned: Str = defmt::intern!("The quick brown fox jumps over the lazy dog");
defmt::info!("{=istr}", interned);
//                      ^^^^^^^^^ bandwidth-use <= 2 bytes
```

> [!IMPORTANT]
> This was a contrived example to show the difference in bandwidth use.
>
> In practice you should use the following, which also interns the log string and uses as little bandwidth as the `{=istr}` version:
>
> ``` rust
> # extern crate defmt;
> defmt::info!("The quick brown fox jumps over the lazy dog");
> ```

## `defmt::file!()`

The `defmt::file!()` macro returns an interned string containing the path of the source file it is invoked in, analogous to [`core::file!()`]:

``` rust,ignore
let file: defmt::Str = defmt::file!();
defmt::error!("parse failed in {=istr}", file);
```

Unlike `core::file!()`, the path is interned, so logging it transmits only a small string index instead of the whole path.

> [!NOTE]
> `defmt::file!()` requires rustc 1.88 or newer.

[`core::file!()`]: https://doc.rust-lang.org/core/macro.file.html
[`defmt::Str`]: https://docs.rs/defmt/*/defmt/struct.Str.html
[`intern!`]: https://docs.rs/defmt/*/defmt/macro.intern.html
