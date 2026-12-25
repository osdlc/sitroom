# Level 2: with the TypeScript SDK

**What it adds over the raw protocol:** `serve` runs the loop, a thrown error becomes the right error
code, `withDefaults` refuses unknown settings, and the types check the view in your editor.
`sitroom-plugin.ts` is the SDK: one file, no packages, a copy of
[`sdk/typescript`](../../../sdk/typescript/README.md).

**What it costs:** Node 24 or Bun, and the most memory of these versions (45 to 140 MB for a Node plugin
in the [benchmark](../../../docs/modules.md#built-in-or-plugin)).

[All versions compared](../README.md)
