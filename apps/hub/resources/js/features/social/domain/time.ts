export function wallTime(epoch: number, zone: string) {
    return new Intl.DateTimeFormat('sv-SE', {
        timeZone: zone,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        hourCycle: 'h23',
    })
        .format(epoch * 1000)
        .replace(' ', 'T');
}

// Probe both sides of daylight saving transitions. Reject gaps and ambiguous times.
export function instant(local: string, zone: string) {
    const target = Date.parse(local + 'Z') / 1000;
    if (!Number.isFinite(target)) return null;
    const matches = new Set<number>();
    for (const probe of [target - 86400, target, target + 86400]) {
        const offset = Date.parse(wallTime(probe, zone) + 'Z') / 1000 - probe;
        if (wallTime(target - offset, zone) === local) matches.add(target - offset);
    }
    return matches.size === 1 ? [...matches][0] : null;
}

// A post needs a few minutes of lead time, and the composer offers quarter hours.
const LEAD_MINUTES = 5;
const STEP_MINUTES = 15;

/**
 * The first minute, on the quarter hour, of `hour` on `day` in `zone` that a post can take at `now`
 * (milliseconds): far enough ahead, and a wall time that names exactly one instant. A clock change
 * can skip a time or show it twice, and neither can be scheduled. Null when the hour has none.
 */
export function openSlotMinute(day: string, hour: number, zone: string, now: number): number | null {
    const earliest = now + LEAD_MINUTES * 60_000;
    for (let minute = 0; minute < 60; minute += STEP_MINUTES) {
        const at = instant(`${day}T${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}`, zone);
        if (at !== null && at * 1000 >= earliest) return minute;
    }
    return null;
}
