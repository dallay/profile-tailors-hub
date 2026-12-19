export type VisitorRange = '90d' | '30d' | '7d';

type DatedPoint = {
    date: Date;
};

const rangeDays: Record<VisitorRange, number> = {
    '90d': 90,
    '30d': 30,
    '7d': 7,
};

export function filterVisitorsByRange<T extends DatedPoint>(
    points: readonly T[],
    range: VisitorRange,
    referenceDate: Date,
): T[] {
    const startDate = new Date(referenceDate);
    startDate.setUTCDate(startDate.getUTCDate() - rangeDays[range]);

    return points.filter((point) => point.date >= startDate && point.date <= referenceDate);
}
