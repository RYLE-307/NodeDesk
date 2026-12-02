# NodeDesk local patch

Source: psmux/DeskVNC commit e80c515d94c5d91ec16f3bdb4439ed83c949437f,
crates/remote-core (0.35.3). Complete source and upstream MIT/Apache license
texts are retained. Cargo workspace values are expanded; sibling dependencies
remain pinned to the same commit.

Credentials derives Zeroize and ZeroizeOnDrop so every owned credential clone,
including failed/cancelled prompts and pre-session options, wipes its buffers
when released. Debug redaction and protocol policies are unchanged.
No claim is made about allocator copies, OS, TLS internals or WebView memory.
