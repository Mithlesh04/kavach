// Open-model HTTP load, from Rath's benchmarks: requests arrive at RATE per second
// whatever the server does, so stalls show up as slow or failed requests.
//   k6 run -e TARGET=http://127.0.0.1:18080 -e ROUTE=json -e RATE=5000 -e DURATION=30s benchmarks/http/k6.js
// ROUTE has no leading `/`: Git Bash on Windows would turn it into a path.
import http from "k6/http";
import { check } from "k6";

const rate = Number(__ENV.RATE || 2000);

export const options = {
  discardResponseBodies: true,
  summaryTrendStats: ["p(50)", "p(90)", "p(95)", "p(99)", "p(99.9)", "max"],
  scenarios: {
    open: {
      executor: "constant-arrival-rate",
      rate: rate,
      timeUnit: "1s",
      duration: __ENV.DURATION || "30s",
      preAllocatedVUs: Math.max(100, Math.ceil(rate / 10)),
      maxVUs: Math.max(500, rate),
    },
  },
  thresholds: { http_req_failed: ["rate<0.001"] },
};

const url = `${__ENV.TARGET || "http://127.0.0.1:18080"}/${(__ENV.ROUTE || "json").replace(/^\//, "")}`;

export default function () {
  const r = http.get(url);
  check(r, { "status 200": (x) => x.status === 200 });
}
