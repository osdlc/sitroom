// Level 2, applet: the raw protocol in Go, standard library only.
//
//	sitroom plugin-check --plugin-config '{"url":"http://127.0.0.1:8099/stats"}' -- go run main.go
package main

import (
	"bufio"
	"bytes"
	"encoding/json"
	"fmt"
	"net/http"
	"os"
	"strings"
	"time"
)

type object = map[string]any

type rpcError struct {
	Code    int    `json:"code"`
	Message string `json:"message"`
}

type request struct {
	ID     json.RawMessage `json:"id"`
	Method string          `json:"method"`
	Params struct {
		Config json.RawMessage `json:"config"`
	} `json:"params"`
}

type settings struct {
	URL    string  `json:"url"`
	WarnAt float64 `json:"warn_at"`
}

// Pointers, so a missing number is an error and not 0.
type stats struct {
	At      *int64 `json:"at"`
	Waiting *int64 `json:"waiting"`
	Workers *int64 `json:"workers"`
	P99     *int64 `json:"p99_ms"`
}

var (
	config = settings{WarnAt: 100}
	client = http.Client{Timeout: 10 * time.Second}
)

func initialize(raw json.RawMessage) (any, *rpcError) {
	if len(raw) > 0 {
		decoder := json.NewDecoder(bytes.NewReader(raw))
		decoder.DisallowUnknownFields()
		if err := decoder.Decode(&config); err != nil {
			return nil, &rpcError{-32002, err.Error()}
		}
	}
	if !strings.HasPrefix(config.URL, "http://") && !strings.HasPrefix(config.URL, "https://") {
		return nil, &rpcError{-32002, "set `url` to an http(s) URL"}
	}
	return object{"manifest": object{
		"id": "applet-go", "name": "Queue", "contract_version": "0.1",
		"refresh":  object{"mode": "poll", "interval_ms": 5000, "min_interval_ms": 1000},
		"layout":   object{"size": "medium"},
		"commands": []any{},
	}}, nil
}

func fetch() (s stats, err error) {
	resp, err := client.Get(config.URL)
	if err != nil {
		return s, err
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return s, fmt.Errorf("HTTP %s", resp.Status)
	}
	if err = json.NewDecoder(resp.Body).Decode(&s); err != nil {
		return s, err
	}
	if s.At == nil || s.Waiting == nil || s.Workers == nil || s.P99 == nil {
		return s, fmt.Errorf("a number is missing")
	}
	return s, nil
}

func render() (any, *rpcError) {
	s, err := fetch()
	if err != nil {
		fmt.Fprintln(os.Stderr, err) // sitroom's log
		return nil, &rpcError{-32001, "can't read the queue stats from " + config.URL}
	}
	status := "ok"
	if float64(*s.Waiting) > config.WarnAt {
		status = "warn"
	}
	return object{
		"status":  status,
		"summary": fmt.Sprintf("Waiting %d · Workers %d · p99 %d ms", *s.Waiting, *s.Workers, *s.P99),
		"root": object{"type": "column", "children": []any{
			object{"type": "row", "children": []any{
				object{"type": "stat", "label": "Waiting", "value": fmt.Sprint(*s.Waiting)},
				object{"type": "stat", "label": "Workers", "value": fmt.Sprint(*s.Workers)},
				object{"type": "stat", "label": "p99", "value": fmt.Sprint(*s.P99), "unit": "ms"},
			}},
			object{"type": "series", "id": "waiting", "label": "Waiting", "series": []any{
				object{"name": "waiting", "points": []any{[]int64{*s.At, *s.Waiting}}},
			}},
		}},
	}, nil
}

func main() {
	out := json.NewEncoder(os.Stdout) // ends each message with a newline
	lines := bufio.NewScanner(os.Stdin)
	lines.Buffer(nil, 1024*1024)
	for lines.Scan() {
		var req request
		if err := json.Unmarshal(lines.Bytes(), &req); err != nil {
			fmt.Fprintln(os.Stderr, "not JSON:", err)
			continue
		}
		if req.Method == "exit" {
			return
		}
		if len(req.ID) == 0 {
			continue // a notification
		}
		var result any
		var failure *rpcError
		switch req.Method {
		case "initialize":
			result, failure = initialize(req.Params.Config)
		case "view/render":
			result, failure = render()
		case "shutdown":
		default:
			failure = &rpcError{-32601, "unknown method " + req.Method}
		}
		if failure != nil {
			out.Encode(object{"jsonrpc": "2.0", "id": req.ID, "error": failure})
		} else {
			out.Encode(object{"jsonrpc": "2.0", "id": req.ID, "result": result})
		}
	}
}
