# cal in rust

A reiplementation of unix cli cal in rust

Only std library, calculated by hand

Im write it by myself, not copy C version logic, so it may be different.

## Current usage
if run it without args - program display current month
```
cargo run 
```
You can provide args in this order: **year** **month**
```
cargo run 2026 12
```

You can also display whole year: 
```
cargo run 2026
```
