# Level 2, applet: the raw protocol in Ruby, standard library only.
#
#   sitroom plugin-check --plugin-config '{"url":"http://127.0.0.1:8099/stats"}' -- ruby queue.rb

require "json"
require "net/http"

class RpcError < StandardError
  attr_reader :code

  def initialize(code, message)
    super(message)
    @code = code
  end
end

$config = { "url" => "", "warn_at" => 100 }

def start(params)
  user = params["config"].nil? ? {} : params["config"]
  raise RpcError.new(-32002, "the config must be a mapping") unless user.is_a?(Hash)

  unknown = user.keys - $config.keys
  raise RpcError.new(-32002, "unknown settings: #{unknown.sort.join(", ")}") if unknown.any?
  $config.merge!(user)
  raise RpcError.new(-32002, "set `url` to an http(s) URL") unless $config["url"].to_s.match?(%r{\Ahttps?://})
  raise RpcError.new(-32002, "`warn_at` must be a number") unless $config["warn_at"].is_a?(Numeric)

  { manifest: {
    id: "applet-ruby", name: "Queue", contract_version: "0.1",
    refresh: { mode: "poll", interval_ms: 5000, min_interval_ms: 1000 },
    layout: { size: "medium" }, commands: []
  } }
end

def fetch
  uri = URI($config["url"])
  options = { use_ssl: uri.scheme == "https", open_timeout: 10, read_timeout: 10 }
  response = Net::HTTP.start(uri.host, uri.port, **options) { |http| http.get(uri.request_uri) }
  raise "HTTP #{response.code}" unless response.is_a?(Net::HTTPSuccess)

  numbers = JSON.parse(response.body).values_at("at", "waiting", "workers", "p99_ms")
  whole = ->(n) { n % 1 == 0 && n.abs < 9e15 }
  unless numbers.all? { |n| n.is_a?(Numeric) && n.to_f.finite? } && whole.call(numbers[0])
    raise "a number is missing or wrong"
  end

  numbers.map { |n| n == n.to_i ? n.to_i : n } # 14.0 as 14
rescue StandardError => e
  warn e.message # sitroom's log
  raise RpcError.new(-32001, "can't read the queue stats from #{$config["url"]}")
end

def render
  at, waiting, workers, p99 = fetch
  {
    status: waiting > $config["warn_at"] ? "warn" : "ok",
    summary: "Waiting #{waiting} · Workers #{workers} · p99 #{p99} ms",
    root: { type: "column", children: [
      { type: "row", children: [
        { type: "stat", label: "Waiting", value: waiting.to_s },
        { type: "stat", label: "Workers", value: workers.to_s },
        { type: "stat", label: "p99", value: p99.to_s, unit: "ms" }
      ] },
      { type: "series", id: "waiting", label: "Waiting",
        series: [{ name: "waiting", points: [[at, waiting]] }] }
    ] }
  }
end

$stdout.sync = true
$stdin.each_line do |line|
  message = JSON.parse(line)
  break if message["method"] == "exit"
  next unless message.key?("id") # a notification

  begin
    result =
      case message["method"]
      when "initialize" then start(message["params"] || {})
      when "view/render" then render
      when "shutdown" then nil
      else raise RpcError.new(-32601, "unknown method #{message["method"]}")
      end
    puts JSON.generate(jsonrpc: "2.0", id: message["id"], result: result)
  rescue RpcError => e
    puts JSON.generate(jsonrpc: "2.0", id: message["id"], error: { code: e.code, message: e.message })
  end
end
