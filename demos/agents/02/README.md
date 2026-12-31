# A typed client in Rust

`src/lib.rs` has the types of an answer. Three functions are still `todo`: `read`, `text` and
`open_calls`. The tests read two stored answers, so they need no key and no network.

```text
cargo test        # red
cargo test        # green, with the three functions
```

`solution.patch` is one way to write them. After it, the check changes one word in a stored answer,
and the client says so.

## Where the answers come from

Google prints them in the API reference. They are not recorded by us, and the ids in them are
examples. The address and the day are in the first line of each file, in `app/agent/tests`.

The client that the next demos use is `app/agent`. It has the same types, and reads more strictly.
