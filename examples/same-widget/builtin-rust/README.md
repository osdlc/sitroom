# Built-in module

**What it adds over an applet:** no process and no protocol. It runs inside sitroom, shares its HTTP
client, has a catalog entry with a settings form, and could push views.

**What it costs:** it has to be part of sitroom. The `Module` trait is
[internal](../../../docs/api-levels.md#built-in-module) and changes without notice, so this is for code in
this repository only. This example is in no bundle, so the `sitroom` program doesn't have it.
[Adding a module to a bundle](../../../docs/modules.md#adding-a-module-to-a-bundle) has the steps, and
[the rule](../../../docs/modules.md#built-in-or-plugin) for what belongs there.

[All versions compared](../README.md)
