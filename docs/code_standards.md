# Coding Standards

These standards are expected to be used in the development of all code in this repository. No one is looking over your shoulder so if you write all your code before tests, no one will know unless the tests make no sense for the functionality.

## Test Driven Development (TDD)

Many talented people have written on the pros and cons of TDD, and every ones various approach should be suited to the project and scope of the implementation. If you do not know what TDD is check out this [Video](https://youtu.be/RrFXxaH2sFc) which I found helpful expanding my practical knowledge.

**A quick refresher for everyone:**

First gather requirements, edge cases, and expected behaviors for the issue you are working on.

1. 🔴 Write a test for one item on the list, this should fail as you have not implemented it yet.
2. 🟢 Implement the bare minimum code for the test to pass. It's okay to write sloppy code here, we'll be back.
3. 🔃 Refactor for readability, and maintainability, ensuring the test works after each change.

Once the code is acceptable, grab the next item and start again at step one with that item. After each pass ensure all tests pass and fix any regressions before moving on.

## Documentation

Code should be self documenting for the most part, and comments outside rust-doc should be minimal.

### Naming

✅ Prefer descriptive and narrative naming to short or easy to type names. The contents of variables should be clear from the name. What the function does should be easy to infer from the name, arguments, and return.

```rust
Impl CueList {
    pub fn goto_cue_with_time(
        &self,
        cue: Cue,
        time: Flicks
    ) -> Return<(), CueListError> {
        todo!()
    }
}
```

❌ Avoid very truncated names with only one or two characters unless it is a common or easily read abbreviation. Internally in things like loops you may use variables like `i` for index where its meaning is clear, otherwise spell out `index`. Some common abbreviations are `impl`, `arr`, `prev`, `next`, `curr`. Additionally, some idiomatic rust abbreviations such as `f` for std::fmt::Formatter where the function is short and the meaning of the variable is very clear, and follows standard rust patterns.

### Doc Comments

All public structs, enums, functions, traits etc. must have accompanying rust doc. In crates the rust-doc should include examples of use with a doc test and clearly explained error and panic sections. See the [Rust Doc Book](https://doc.rust-lang.org/stable/rustdoc/index.html) for examples and best practices.

 ### Comments

 If you find yourself writing a lot of comments outside of doc comments in the code, it is a good indication that your code is not self documenting, or you like overexplain everything.

 ✅ Prefer comments that explain the reason you are doing something a certain way so future contributors may follow your logic. Keep the comments simple and avoid narratives. They should be like an aside to your buddy coding next to you who asks why you did it that way.

 ```rust
// Using `Flicks` here for accuracy as this needs to sync with the show clock.
let cue_duration = Flicks::from_duration(duration)?;
 ```

🟥 Avoid describing what the code is doing.

```rust
// adding time and duration.
let total = time + duration;
```

## Style

We recommend contributors reference the [Rust Style Guide](https://doc.rust-lang.org/style-guide/) for most style questions. Any variants or additional style guidance will be listed here. You should also reference the workspace [`Cargo.toml`](../Cargo.toml), [`clippy.toml`](../clippy.toml), and [`rustfmt.toml`](../rustfmt.toml) for rules.

* `rust-doc` comments are required for all `pub` elements.
    * We recommend writing these as you go to ensure it does not become overwhelming, and they may help reason about usage and function.

---
*No LLMs were used on this document*
