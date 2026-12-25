# Level 2: the raw protocol in Go

**What it adds over applet-ruby:** it compiles to one program, so the machine it runs on needs nothing
installed. Standard library only.

**What it costs:** more lines, and a build. The package uses `go run` so that you can try it as it
is. Compiling for the first time can take longer than the 30 seconds sitroom waits, so run it once by
hand, or build it (`go build -o queue main.go`) and use `run: [./queue]`.

[All versions compared](../README.md)
