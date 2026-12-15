import bytes from 'bytes';
import {
  ActivityIcon,
  DownloadIcon,
  FileDownIcon,
  GaugeIcon,
  GlobeIcon,
  HardDriveIcon,
  LoaderCircle,
  TriangleAlertIcon,
} from 'lucide-react';
import { useMemo } from 'react';
import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from 'recharts';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import apiGetUserOrganizationUsage, {
  OrganizationUsage,
  UsageBucket,
  UsageTimelinePoint,
} from '~/api/user/organization/usage.ts';
import { Organization } from '~/api/user/organizations.ts';
import StatCard from '~/components/stat-card.tsx';
import TopList from '~/components/top-list.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import { ChartContainer, ChartTooltip, ChartTooltipContent } from '~/components/ui/chart.tsx';
import { Input } from '~/components/ui/input.tsx';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '~/components/ui/select.tsx';

const DAY = 86400;
const FILE_TRACKING_START = Date.UTC(2026, 7, 21) / 1000;
const MAX_POINTS = 1000;

const RANGES = [
  { value: '24h', label: 'Last 24 hours', seconds: DAY },
  { value: '7d', label: 'Last 7 days', seconds: 7 * DAY },
  { value: '30d', label: 'Last 30 days', seconds: 30 * DAY },
  { value: '90d', label: 'Last 90 days', seconds: 90 * DAY },
  { value: '1y', label: 'Last year', seconds: 365 * DAY },
  { value: 'all', label: 'All time', seconds: null },
  { value: 'custom', label: 'Custom range', seconds: null },
] as const;

const BUCKETS: { value: UsageBucket; label: string; seconds: number }[] = [
  { value: 'hour', label: 'Hourly', seconds: 3600 },
  { value: 'day', label: 'Daily', seconds: DAY },
  { value: 'week', label: 'Weekly', seconds: 7 * DAY },
  { value: 'month', label: 'Monthly', seconds: 28 * DAY },
];

const METRICS: {
  value: keyof Omit<UsageTimelinePoint, 'time'>;
  label: string;
  color: number;
  format: (value: number) => string;
}[] = [
  { value: 'requests', label: 'Requests', color: 1, format: (value) => value.toLocaleString() },
  { value: 'uniqueIps', label: 'Unique IPs', color: 2, format: (value) => value.toLocaleString() },
  { value: 'errors', label: 'Errors', color: 5, format: (value) => value.toLocaleString() },
  { value: 'downloads', label: 'Downloads', color: 4, format: (value) => value.toLocaleString() },
  { value: 'bytes', label: 'Bandwidth', color: 3, format: (value) => formatBytes(value) },
];

const KIND_LABELS: Record<string, string> = {
  lookup: 'Build lookups',
  builds: 'Build listings',
  other: 'Other endpoints',
};

const formatBytes = (value: number) => bytes(value) ?? '0B';

const toDateInput = (unix: number) => new Date(unix * 1000).toISOString().slice(0, 10);
const fromDateInput = (value: string) => {
  const time = Date.parse(`${value}T00:00:00Z`);
  return Number.isNaN(time) ? null : time / 1000;
};

const change = (current: number, previous: number) => {
  if (previous === 0) return current === 0 ? 0 : null;
  return ((current - previous) / previous) * 100;
};

const formatBucket = (unix: number, bucket: UsageBucket) =>
  new Date(unix * 1000).toLocaleString(undefined, {
    timeZone: 'UTC',
    year: bucket === 'month' || bucket === 'week' ? 'numeric' : undefined,
    month: 'short',
    day: bucket === 'month' ? undefined : 'numeric',
    hour: bucket === 'hour' ? 'numeric' : undefined,
    minute: bucket === 'hour' ? '2-digit' : undefined,
  });

function exportCsv(organization: Organization, usage: OrganizationUsage) {
  const rows = [
    ['time', 'requests', 'unique_ips', 'errors', 'downloads', 'bytes'],
    ...usage.timeline.map((point) => [
      new Date(point.time * 1000).toISOString(),
      point.requests,
      point.uniqueIps,
      point.errors,
      point.downloads,
      point.bytes,
    ]),
  ];

  const url = URL.createObjectURL(new Blob([rows.map((row) => row.join(',')).join('\n')], { type: 'text/csv' }));
  const link = document.createElement('a');
  link.href = url;
  link.download = `${organization.name}-usage-${toDateInput(usage.start)}-${toDateInput(usage.end - 1)}-${usage.bucket}.csv`;
  link.click();
  URL.revokeObjectURL(url);
}

type UsageSectionProps = {
  organization: Organization;
  searchParams: URLSearchParams;
  setParams: (updates: Record<string, string | number | null | undefined>) => void;
};

export default function UsageSection({ organization, searchParams, setParams }: UsageSectionProps) {
  const range = RANGES.find((entry) => entry.value === searchParams.get('range')) ?? RANGES[2];
  const from = searchParams.get('from') ?? '';
  const to = searchParams.get('to') ?? '';
  const metric = METRICS.find((entry) => entry.value === searchParams.get('metric')) ?? METRICS[0];

  const window = useMemo(() => {
    const now = Math.ceil(Date.now() / 1000 / 300) * 300;
    const created = Math.floor(new Date(organization.created).getTime() / 1000 / DAY) * DAY;

    if (range.value === 'all') return { start: created, end: now };
    if (range.value === 'custom') {
      const start = fromDateInput(from) ?? now - 30 * DAY;
      const end = Math.min((fromDateInput(to) ?? now) + DAY, now + DAY);

      return { start, end: Math.max(end, start + DAY) };
    }

    return { start: now - range.seconds, end: now };
  }, [range, from, to, organization.created]);

  const span = window.end - window.start;
  const requestedBucket = BUCKETS.find((entry) => entry.value === searchParams.get('bucket'));
  const bucket = requestedBucket && span / requestedBucket.seconds <= MAX_POINTS ? requestedBucket.value : undefined;

  const {
    data: usage,
    isFetching,
    error,
  } = useQuery({
    queryKey: ['organization', organization.id, 'usage', window.start, window.end, bucket],
    queryFn: () => apiGetUserOrganizationUsage(organization.id, window.start, window.end, bucket),
    placeholderData: keepPreviousData,
    staleTime: 60_000,
  });

  const timeline = useMemo(
    () =>
      (usage?.timeline ?? []).map((point) => ({
        ...point,
        label: formatBucket(point.time, usage!.bucket),
      })),
    [usage],
  );

  const showChange = range.value !== 'all';
  const delta = (current: number, previous: number) => (showChange ? change(current, previous) : undefined);
  const share = (requests: number) => (usage && usage.totals.requests > 0 ? requests / usage.totals.requests : 0);

  const requestEntries = (entries: { label: string; requests: number; uniqueIps: number }[], labels = {}) =>
    entries.map((entry) => ({
      label: (labels as Record<string, string>)[entry.label] ?? entry.label,
      value: entry.requests.toLocaleString(),
      sub: `${(share(entry.requests) * 100).toFixed(1)}% · ${entry.uniqueIps.toLocaleString()} IPs`,
      share: share(entry.requests),
    }));

  return (
    <div className={'flex flex-col gap-2'}>
      <Card className={'p-3'}>
        <div className={'flex flex-row flex-wrap items-center gap-2'}>
          <Select
            value={range.value}
            onValueChange={(value) =>
              setParams({
                range: value === '30d' ? null : value,
                from: value === 'custom' ? toDateInput(window.start) : null,
                to: value === 'custom' ? toDateInput(window.end - 1) : null,
              })
            }
          >
            <SelectTrigger className={'w-[12em]'}>
              <SelectValue placeholder={'Range'} />
            </SelectTrigger>
            <SelectContent>
              {RANGES.map((entry) => (
                <SelectItem key={entry.value} value={entry.value}>
                  {entry.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>

          {range.value === 'custom' && (
            <div className={'flex flex-row items-center gap-2'}>
              <Input
                type={'date'}
                className={'w-[10em]'}
                value={from}
                min={toDateInput(new Date(organization.created).getTime() / 1000)}
                max={to || undefined}
                onChange={(e) => setParams({ from: e.target.value })}
              />
              <span className={'text-sm text-muted-foreground'}>to</span>
              <Input
                type={'date'}
                className={'w-[10em]'}
                value={to}
                min={from || undefined}
                max={toDateInput(Date.now() / 1000)}
                onChange={(e) => setParams({ to: e.target.value })}
              />
            </div>
          )}

          <Select
            value={bucket ?? 'auto'}
            onValueChange={(value) => setParams({ bucket: value === 'auto' ? null : value })}
          >
            <SelectTrigger className={'w-[10em]'}>
              <SelectValue placeholder={'Granularity'} />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={'auto'}>Automatic</SelectItem>
              {BUCKETS.map((entry) => (
                <SelectItem key={entry.value} value={entry.value} disabled={span / entry.seconds > MAX_POINTS}>
                  {entry.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>

          {isFetching && <LoaderCircle className={'animate-spin text-muted-foreground'} size={18} />}

          <span className={'ml-auto text-xs text-muted-foreground'}>
            {usage
              ? `${formatBucket(usage.start, 'hour')} – ${formatBucket(usage.end, 'hour')} UTC`
              : 'Times are in UTC'}
          </span>
        </div>
      </Card>

      {error && (
        <Card className={'p-4 flex flex-row items-center text-sm text-red-400'}>
          <TriangleAlertIcon size={16} className={'mr-2'} />
          Failed to load usage for this range.
        </Card>
      )}

      <div className={'grid gap-2 grid-cols-1 md:grid-cols-2 xl:grid-cols-3'}>
        <StatCard
          icon={ActivityIcon}
          label={'Requests'}
          value={usage?.totals.requests}
          change={usage && delta(usage.totals.requests, usage.previous.requests)}
        />
        <StatCard
          icon={GlobeIcon}
          label={'Unique IPs'}
          value={usage?.totals.uniqueIps}
          change={usage && delta(usage.totals.uniqueIps, usage.previous.uniqueIps)}
          hint={
            usage
              ? `${usage.totals.countries.toLocaleString()} countries · ${usage.totals.userAgents.toLocaleString()} user agents`
              : undefined
          }
        />
        <StatCard
          icon={TriangleAlertIcon}
          label={'Errors'}
          value={usage?.totals.errors}
          change={usage && delta(usage.totals.errors, usage.previous.errors)}
          invertChange
          hint={
            usage && usage.totals.requests > 0
              ? `${((usage.totals.errors / usage.totals.requests) * 100).toFixed(2)}% of requests`
              : undefined
          }
        />
        <StatCard
          icon={FileDownIcon}
          label={'Downloads'}
          value={usage?.totals.downloads}
          change={usage && delta(usage.totals.downloads, usage.previous.downloads)}
        />
        <StatCard
          icon={DownloadIcon}
          label={'Bandwidth'}
          value={usage ? formatBytes(usage.totals.bytes) : undefined}
          change={usage && delta(usage.totals.bytes, usage.previous.bytes)}
        />
        <StatCard
          icon={GaugeIcon}
          label={'Average Response Time'}
          value={usage ? `${usage.totals.avgTime.toFixed(1)}ms` : undefined}
        />
      </div>

      <Card className={'p-4'}>
        <div className={'flex flex-row flex-wrap items-center justify-between gap-2 mb-2'}>
          <h2 className={'text-lg font-semibold'}>{metric.label} Over Time</h2>

          <div className={'flex flex-row flex-wrap items-center gap-1'}>
            {METRICS.map((entry) => (
              <Button
                key={entry.value}
                size={'sm'}
                variant={entry.value === metric.value ? 'default' : 'secondary'}
                onClick={() => setParams({ metric: entry.value === 'requests' ? null : entry.value })}
              >
                {entry.label}
              </Button>
            ))}
            <Button
              size={'sm'}
              variant={'outline'}
              disabled={!usage}
              onClick={() => usage && exportCsv(organization, usage)}
            >
              <HardDriveIcon size={14} />
              CSV
            </Button>
          </div>
        </div>

        {!usage ? (
          <div className={'w-full h-80 flex flex-row items-center justify-center'}>
            <LoaderCircle className={'animate-spin'} />
          </div>
        ) : (
          <ChartContainer config={{}} className={'w-full h-80'}>
            <BarChart data={timeline} layout={'horizontal'}>
              <ChartTooltip
                content={
                  <ChartTooltipContent formatter={(value) => `${metric.label}: ${metric.format(Number(value))}`} />
                }
              />
              <CartesianGrid vertical={false} />
              <YAxis
                dataKey={metric.value}
                type={'number'}
                tickFormatter={(value) =>
                  metric.value === 'bytes' ? formatBytes(Number(value)) : Number(value).toLocaleString()
                }
              />
              <XAxis dataKey={'label'} type={'category'} minTickGap={24} />
              <Bar fill={`hsl(var(--chart-${metric.color}))`} dataKey={metric.value} radius={2} />
            </BarChart>
          </ChartContainer>
        )}

        {usage && usage.start < FILE_TRACKING_START && (metric.value === 'downloads' || metric.value === 'bytes') && (
          <p className={'text-xs text-muted-foreground mt-2'}>
            Download and bandwidth tracking started on {toDateInput(FILE_TRACKING_START)}; earlier periods show no data.
          </p>
        )}
      </Card>

      <div className={'grid gap-2 grid-cols-1 xl:grid-cols-2'}>
        <TopList title={'Server Types'} entries={requestEntries(usage?.types ?? [])} />
        <TopList title={'Versions'} entries={requestEntries(usage?.versions ?? [])} />
        <TopList title={'Request Kinds'} entries={requestEntries(usage?.kinds ?? [], KIND_LABELS)} />
        <TopList
          title={'Status Codes'}
          entries={(usage?.statuses ?? []).map((entry) => ({
            label: String(entry.status),
            value: entry.requests.toLocaleString(),
            sub: `${(share(entry.requests) * 100).toFixed(1)}%`,
            share: share(entry.requests),
          }))}
        />
        <TopList title={'Endpoints'} entries={requestEntries(usage?.paths ?? [])} />
        <TopList title={'User Agents'} entries={requestEntries(usage?.userAgents ?? [])} />
        <TopList title={'Origins'} entries={requestEntries(usage?.origins ?? [])} />
        <TopList title={'Countries'} entries={requestEntries(usage?.countries ?? [])} />
        <TopList
          title={'Downloads by File Type'}
          emptyText={'No downloads in this window.'}
          entries={(usage?.extensions ?? []).map((entry) => ({
            label: `.${entry.label}`,
            value: formatBytes(entry.bytes),
            sub: `${entry.requests.toLocaleString()} downloads`,
            share: usage && usage.totals.bytes > 0 ? entry.bytes / usage.totals.bytes : 0,
          }))}
        />
      </div>
    </div>
  );
}
