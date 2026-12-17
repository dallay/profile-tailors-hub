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
