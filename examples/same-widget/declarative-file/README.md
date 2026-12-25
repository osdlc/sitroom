# Level 1: the `file` built-in and a script

**What it adds over declarative-http:** the whole view, chart and status included, because the script
writes it. It works for anything a script can reach, and the file can come from another machine.

**What it costs:** something else has to run the script. From cron, every minute:

```
* * * * * /path/to/queue.sh http://127.0.0.1:8099/stats /tmp/queue.json
```

Sitroom can't tell that a script failed or that cron stopped: the file just stays as it was. So the
script writes a view that says it failed. It can't do that if it never runs.

[All versions compared](../README.md)
