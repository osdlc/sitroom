# Level 2: the raw protocol in a shell

**What it adds over declarative-file:** sitroom runs it. There is no cron job, the refresh and the
settings are in sitroom's config, a wrong setting is refused with a message, and a failure marks the
tile stale by itself.

**What it costs:** a shell that stays running, and a few `jq` processes for each refresh. JSON in a
shell is hard to read past this size.

[All versions compared](../README.md)
