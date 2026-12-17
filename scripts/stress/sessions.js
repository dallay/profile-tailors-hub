/* global __ENV, open */
import http from 'k6/http';
import { Counter } from 'k6/metrics';

const base = __ENV.STRESS_TARGET;
if (!/^http:\/\/127\.0\.0\.1:[1-9]\d{0,4}$/.test(base)) {
    throw new Error('Use scripts/stress/run.sh to provision a disposable loopback target.');
}

const authCookies = Object.fromEntries(
    Object.entries(JSON.parse(open(__ENV.STRESS_COOKIES))).map(([name, value]) => [name, { value, replace: true }]),
);
const capacity = __ENV.STRESS_PROFILE === 'capacity';
const dashboardAccepted = new Counter('dashboard_accepted');
const accepted = new Counter('sessions_accepted');
const rateLimited = new Counter('responses_429');
export const options = {
    discardResponseBodies: true,
    scenarios: {
        sessions: {
            executor: 'ramping-arrival-rate',
            startRate: 1,
            timeUnit: '1s',
            preAllocatedVUs: capacity ? 30 : 10,
            maxVUs: capacity ? 100 : 10,
            stages: capacity
                ? [
                      { target: 20, duration: '20s' },
                      { target: 100, duration: '30s' },
                      { target: 100, duration: '30s' },
                      { target: 0, duration: '15s' },
                  ]
                : [
                      { target: 5, duration: '5s' },
                      { target: 5, duration: '5s' },
                      { target: 0, duration: '2s' },
                  ],
        },
    },
    thresholds: {
        http_req_duration: ['p(95)<1000'],
        http_req_failed: ['rate<0.01'],
        responses_429: ['count==0'],
        dropped_iterations: ['count==0'],
        sessions_accepted: ['count>0'],
        dashboard_accepted: ['count>0'],
    },
};
export default function exerciseScheduler() {
    // The default per-iteration cookie reset creates a new database-backed session.
    const response = http.get(base + '/register', {
        redirects: 0,
        timeout: '5s',
        responseCallback: http.expectedStatuses(200),
    });
    accepted.add(response.status === 200 && Boolean(response.cookies['XSRF-TOKEN']));
    rateLimited.add(response.status === 429);
    // Explicit cookie overrides isolate the verified user from the fresh guest cookie jar.
    const dashboard = http.get(base + '/', {
        cookies: authCookies,
        redirects: 0,
        timeout: '5s',
        tags: { name: 'Authenticated dashboard' },
        responseCallback: http.expectedStatuses(200),
    });
    dashboardAccepted.add(dashboard.status === 200);
    rateLimited.add(dashboard.status === 429);
}
export function handleSummary(data) {
    const number = (metric, field) => data.metrics[metric]?.values[field] ?? 0;
    const report = {
        dashboards: number('dashboard_accepted', 'count'),
        accepted: number('sessions_accepted', 'count'),
        p95_ms: number('http_req_duration', 'p(95)'),
        error_rate: number('http_req_failed', 'rate'),
        rate_limited: number('responses_429', 'count'),
        dropped_iterations: number('dropped_iterations', 'count'),
    };
    return {
        [__ENV.STRESS_SUMMARY]: JSON.stringify(report),
        stdout: JSON.stringify(report, null, 2) + '\n',
    };
}
