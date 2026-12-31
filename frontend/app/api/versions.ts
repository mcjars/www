import axios from 'axios';
import { Build } from '~/api/builds/index.ts';
import { BASE_URL, Paginated } from '~/api/index.ts';

export type Version = {
  id: string;
  type: 'release' | 'snapshot' | 'beta' | 'alpha';
  supported: boolean;
  protocol: number | null;
  builds: number;
  created: string;
  latest: Pick<Build, 'artifacts'>;
};

type ApiGetVersionsOptions = {
  page: number;
  perPage: number;
  search?: string;
  type?: Version['type'];
};

export default async function apiGetVersions(
  software: string,
  { page, perPage, search, type }: ApiGetVersionsOptions,
): Promise<Paginated<Version>> {
  const { data } = await axios.get<{ versions: Paginated<Version> }>(
    `${BASE_URL}/api/v4/builds/software/${software.toLowerCase()}/versions`,
    { params: { page, per_page: perPage, search, type, fields: 'artifacts' } },
  );

  return data.versions;
}
