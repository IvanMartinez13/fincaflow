import type { ApexOptions } from 'apexcharts';
import { IconChartArea } from '@tabler/icons-react';
import { lazy, Suspense, useEffect, useMemo, useState, type ReactNode } from 'react';
import { Card, Skeleton } from '../ui/primitives';

const ApexClient = lazy(() => import('./apex-client'));
const number = new Intl.NumberFormat('es-ES');
const dayLabel = new Intl.DateTimeFormat('es-ES', { day: 'numeric', month: 'short', timeZone: 'UTC' });
const monthLabel = new Intl.DateTimeFormat('es-ES', { month: 'short', year: '2-digit', timeZone: 'UTC' });
const localTime = new Intl.DateTimeFormat('es-ES', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'Europe/Madrid',
});

export const count = (value: number) => number.format(value);
const localDate = new Intl.DateTimeFormat('es-ES', { dateStyle: 'medium', timeZone: 'Europe/Madrid' });
export const activityDate = (at: string, dateOnly = false) => (dateOnly ? localDate : localTime).format(new Date(at));

const colorTokens = [
    'primary',
    'secondary',
    'muted',
    'line',
    'ink',
    'surface',
    'canvas',
    'info',
    'warning',
    'danger',
    'success',
    'sidebar',
] as const;
type Color = (typeof colorTokens)[number];
type Palette = Record<Color, string>;

export function useChartTheme() {
    const [theme, setTheme] = useState<{ palette: Palette; fontFamily: string; animate: boolean }>();
    useEffect(() => {
        const styles = getComputedStyle(document.documentElement);
        const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
        const palette = Object.fromEntries(
            colorTokens.map((token) => [token, styles.getPropertyValue('--color-' + token).trim()]),
        ) as Palette;
        const apply = () =>
            setTheme({
                palette,
                fontFamily: styles.getPropertyValue('--font-sans').trim(),
                animate: !motion.matches,
            });
        apply();
        motion.addEventListener('change', apply);
        return () => motion.removeEventListener('change', apply);
    }, []);
    return theme;
}

type ChartTheme = ReturnType<typeof useChartTheme>;
type Distribution = { label: string; value: number; color: Color }[];
type TrendSeries = readonly { name: string; values: number[]; color: Color }[];

function baseOptions(theme: NonNullable<ChartTheme>): ApexOptions {
    const { palette, fontFamily, animate } = theme;
    return {
        chart: {
            fontFamily,
            foreColor: palette.muted,
            toolbar: { show: false },
            accessibility: { enabled: false },
            zoom: { enabled: false },
            redrawOnParentResize: true,
            redrawOnWindowResize: true,
            animations: { enabled: animate, speed: 250, dynamicAnimation: { enabled: false } },
            parentHeightOffset: 0,
        },
        grid: { borderColor: palette.line, strokeDashArray: 4, padding: { left: 4, right: 9 } },
        dataLabels: { enabled: false },
        legend: { show: false },
        tooltip: { theme: 'light', y: { formatter: count } },
        noData: { text: 'Sin datos' },
    };
}

export function ChartCard({
    title,
    description,
    children,
    className = '',
    link,
}: {
    title: string;
    description?: string;
    children: ReactNode;
    className?: string;
    link?: ReactNode;
}) {
    return (
        <Card className={'min-w-0 overflow-hidden ' + className}>
            <div className="flex flex-wrap items-start justify-between gap-2 px-4 pt-4 sm:px-5 sm:pt-5">
                <div className="min-w-0">
                    <h2 className="font-semibold tracking-tight">{title}</h2>
                    {description && <p className="mt-1 text-xs leading-5 text-muted sm:text-sm">{description}</p>}
                </div>
                {link}
            </div>
            {children}
        </Card>
    );
}

function ChartLoading({ height }: { height: number }) {
    return (
        <div role="status" className="relative my-2" style={{ height }}>
            <span className="sr-only">Cargando gráfico</span>
            <Skeleton className="absolute inset-2" />
        </div>
    );
}

function ChartEmpty({ height, text }: { height: number; text: string }) {
    return (
        <div
            className="grid place-content-center justify-items-center gap-2 px-4 py-6 text-center text-sm text-muted"
            style={{ minHeight: height }}
        >
            <IconChartArea aria-hidden className="size-5 text-secondary" />
            <p>{text}</p>
        </div>
    );
}

export function TrendChart({
    dates,
    series,
    theme,
    monthly = false,
    empty = 'Sin actividad en el periodo.',
}: {
    dates: string[];
    series: TrendSeries;
    theme: ChartTheme;
    monthly?: boolean;
    empty?: string;
}) {
    const axisSeries = useMemo(
        () =>
            series.map(({ name, values }) => ({
                name,
                data: dates.map((date, index) => ({ x: Date.parse(date), y: values[index] })),
            })),
        [dates, series],
    );
    const options = useMemo<ApexOptions | undefined>(() => {
        if (!theme) return;
        const format = (timestamp: number) => (monthly ? monthLabel : dayLabel).format(timestamp);
        return {
            ...baseOptions(theme),
            colors: series.map(({ color }) => theme.palette[color]),
            stroke: { width: 2.5, curve: 'straight' },
            markers: { size: dates.length < 8 ? 3 : 0, hover: { size: 5 } },
            fill: { type: 'solid', opacity: 0.14 },
            xaxis: {
                type: 'datetime',
                labels: { formatter: (value, timestamp) => (timestamp ? format(timestamp) : String(value)) },
                axisBorder: { show: false },
                axisTicks: { show: false },
            },
            yaxis: { min: 0, forceNiceScale: true, decimalsInFloat: 0, labels: { formatter: count } },
            tooltip: { shared: true, intersect: false, x: { formatter: format }, y: { formatter: count } },
        };
    }, [dates.length, monthly, series, theme]);

    if (!series.some(({ values }) => values.some((value) => value > 0))) {
        return <ChartEmpty height={200} text={empty} />;
    }
    const height = 235;
    return (
        <div className="px-3 pb-3 sm:px-4">
            <div className="mt-3 flex flex-wrap gap-x-4 gap-y-1 px-2 text-xs font-medium text-muted">
                {series.map(({ name, color }) => (
                    <span className="flex items-center gap-2" key={name}>
                        <span
                            aria-hidden
                            className="size-2.5 rounded-full"
                            style={{ backgroundColor: `var(--color-${color})` }}
                        />
                        {name}
                    </span>
                ))}
            </div>
            {!options ? (
                <ChartLoading height={height} />
            ) : (
                <Suspense fallback={<ChartLoading height={height} />}>
                    <div aria-hidden className="min-w-0">
                        <ApexClient type="area" height={height} options={options} series={axisSeries} />
                    </div>
                </Suspense>
            )}
            <details className="rounded-lg border border-line px-3 text-xs text-muted">
                <summary className="cursor-pointer rounded-sm py-2 font-medium">Ver datos del gráfico</summary>
                <table className="mb-2 w-full table-fixed text-left">
                    <thead>
                        <tr>
                            <th scope="col">Fecha</th>
                            {series.map(({ name }) => (
                                <th key={name} scope="col">
                                    {name}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-line">
                        {dates.map((date, index) => (
                            <tr key={date}>
                                <th scope="row" className="py-1 font-normal">
                                    {(monthly ? monthLabel : dayLabel).format(Date.parse(date))}
                                </th>
                                {series.map(({ name, values }) => (
                                    <td key={name}>{count(values[index])}</td>
                                ))}
                            </tr>
                        ))}
                    </tbody>
                </table>
            </details>
        </div>
    );
}

export function DistributionChart({
    entries,
    theme,
    type = 'donut',
    empty = 'Sin datos en este ámbito.',
}: {
    entries: Distribution;
    theme: ChartTheme;
    type?: 'donut' | 'bar';
    empty?: string;
}) {
    const total = entries.reduce((sum, item) => sum + item.value, 0);
    const values = useMemo(() => entries.map(({ value }) => value), [entries]);
    const options = useMemo<ApexOptions | undefined>(() => {
        if (!theme) return;
        const colors = entries.map(({ color }) => theme.palette[color]);
        const labels = entries.map(({ label }) => label);
        const base = baseOptions(theme);
        if (type === 'donut')
            return {
                ...base,
                colors,
                labels,
                stroke: { width: 2, colors: [theme.palette.surface] },
                plotOptions: { pie: { expandOnClick: false, donut: { size: '76%' } } },
            };
        return {
            ...base,
            colors,
            plotOptions: { bar: { horizontal: true, distributed: true, borderRadius: 4, barHeight: '51%' } },
            grid: { ...base.grid, xaxis: { lines: { show: true } }, yaxis: { lines: { show: false } } },
            xaxis: {
                categories: labels,
                min: 0,
                max: Math.max(1, ...values),
                tickAmount: Math.min(4, Math.max(1, ...values)),
                decimalsInFloat: 0,
                labels: { formatter: (value) => count(Number(value)) },
                axisBorder: { show: false },
                axisTicks: { show: false },
            },
            yaxis: { labels: { maxWidth: 134 } },
        };
    }, [entries, theme, type, values]);

    const height = type === 'donut' ? 166 : Math.max(158, entries.length * 24 + 32);
    if (!total) return <ChartEmpty height={height} text={empty} />;
    const details = (
        <ul className={'grid gap-x-4 gap-y-1.5 px-2 pb-1 text-xs ' + (entries.length > 4 ? 'sm:grid-cols-2' : '')}>
            {entries.map(({ label, value, color }) => (
                <li key={label} className="flex min-w-0 items-center gap-1.5">
                    <span
                        className="size-2 shrink-0 rounded-full"
                        aria-hidden
                        style={{ backgroundColor: `var(--color-${color})` }}
                    />
                    <span className="flex-1 text-muted">{label}</span>
                    <strong className="tabular-nums">{count(value)}</strong>
                </li>
            ))}
        </ul>
    );
    return (
        <div className="px-3 pb-3 sm:px-4">
            {!options ? (
                <ChartLoading height={height} />
            ) : (
                <Suspense fallback={<ChartLoading height={height} />}>
                    <div aria-hidden className="relative min-w-0" style={{ minHeight: height }}>
                        <ApexClient
                            options={options}
                            series={type === 'donut' ? values : [{ name: 'Cantidad', data: values }]}
                            type={type}
                            height={height}
                        />
                        {type === 'donut' && (
                            <span className="pointer-events-none absolute inset-0 grid place-content-center pb-1 text-center">
                                <strong className="text-xl tabular-nums">{count(total)}</strong>
                                <span className="text-[0.6875rem] text-muted">Total</span>
                            </span>
                        )}
                    </div>
                </Suspense>
            )}
            {type === 'donut' ? (
                details
            ) : (
                <details className="rounded-lg border border-line px-3 text-xs text-muted">
                    <summary className="cursor-pointer rounded-sm py-2 font-medium">Ver datos del gráfico</summary>
                    {details}
                </details>
            )}
        </div>
    );
}

export function Sparkline({ values, theme, color }: { values: number[]; theme: ChartTheme; color: Color }) {
    const options = useMemo<ApexOptions | undefined>(
        () =>
            theme && {
                ...baseOptions(theme),
                chart: { ...baseOptions(theme).chart, sparkline: { enabled: true }, animations: { enabled: false } },
                colors: [theme.palette[color]],
                tooltip: { enabled: false },
                stroke: { width: 1.75, curve: 'straight' },
                fill: { opacity: 0.14 },
                yaxis: { min: 0 },
            },
        [color, theme],
    );
    if (!options || values.filter((value) => value > 0).length < 2) return null;
    return (
        <div aria-hidden className="h-8 w-20 shrink-0">
            <Suspense fallback={null}>
                <ApexClient type="area" options={options} series={[{ data: values }]} height={32} />
            </Suspense>
        </div>
    );
}
