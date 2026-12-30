# Rust tutorials

A short tour of Rust in eight topics. Each topic has runnable code with tests, and a lesson page that walks through it step by step.

## Run the examples

You need Rust 1.85 or later.

```sh
cargo run     # prints the output of every topic
cargo test    # runs the examples' tests
```

## Open the lesson page

The page reads its lessons from a JSON file, so it has to be served over HTTP. Opening `lessons/index.html` directly from disk will not work. You also need an internet connection, as Alpine.js and the fonts load from a CDN.

With Python:

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory lessons
```

Then open <http://localhost:8000>.

With [lerd](https://github.com/geodro/lerd):

```sh
cd lessons
lerd link rust-tutorials
```

Then open <https://rust-tutorials.test>.

## Topics

Work through them in order, as each one builds on the ones before it.

| Topic | Code |
| --- | --- |
| 1. Basics: variables, types and control flow | [`src/basics.rs`](src/basics.rs) |
| 2. Ownership, borrowing and lifetimes | [`src/ownership.rs`](src/ownership.rs) |
| 3. Structs, enums and pattern matching | [`src/types.rs`](src/types.rs) |
| 4. Traits and generics | [`src/traits.rs`](src/traits.rs) |
| 5. Error handling | [`src/errors.rs`](src/errors.rs) |
| 6. Collections and strings | [`src/collections.rs`](src/collections.rs) |
| 7. Closures and iterators | [`src/closures.rs`](src/closures.rs) |
| 8. Concurrency | [`src/concurrency.rs`](src/concurrency.rs) |

## Change a lesson

| File | What it holds |
| --- | --- |
| [`lessons/lessons.json`](lessons/lessons.json) | The text, code excerpts, pictures and recaps |
| [`lessons/script.js`](lessons/script.js) | Moving between steps, and the sliders' calculations |
| [`lessons/index.html`](lessons/index.html) | The page layout |
| [`lessons/styles.css`](lessons/styles.css) | The styles |

The fields of a step are described at the top of `script.js`. The code excerpts in `lessons.json` are copies, so update them when you change the Rust files.
