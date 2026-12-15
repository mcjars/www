import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';

export type UsageBucket = 'hour' | 'day' | 'week' | 'month';

export type UsageTimelinePoint = {
  time: number;
  requests: number;
  uniqueIps: number;
  errors: number;
  downloads: number;
  bytes: number;
};

export type UsageBreakdown = {
  label: string;
  requests: number;
  uniqueIps: number;
};

export type OrganizationUsage = {
  start: number;
  end: number;
  bucket: UsageBucket;

  totals: {
    requests: number;
    uniqueIps: number;
    errors: number;
    avgTime: number;
    userAgents: number;
    countries: number;
    downloads: number;
    bytes: number;
  };
  previous: {
    start: number;
    end: number;

    requests: number;
    uniqueIps: number;
    errors: number;
    downloads: number;
    bytes: number;
  };
  timeline: UsageTimelinePoint[];

  kinds: UsageBreakdown[];
  types: UsageBreakdown[];
  versions: UsageBreakdown[];
  statuses: { status: number; requests: number }[];
  paths: UsageBreakdown[];
  userAgents: UsageBreakdown[];
  origins: UsageBreakdown[];
  countries: UsageBreakdown[];
  extensions: { label: string; requests: number; bytes: number }[];
};

export default async function apiGetUserOrganizationUsage(
  organization: number,
  start: number,
  end: number,
  bucket?: UsageBucket,
): Promise<OrganizationUsage> {
  const { data } = await axios.get<{
    usage: OrganizationUsage;
  }>(`${BASE_URL}/api/user/organizations/${organization}/usage`, {
    params: { start, end, bucket },
    withCredentials: true,
  });

  return data.usage;
}
