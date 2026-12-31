import axios from 'axios';
import { BASE_URL, Paginated } from '~/api/index.ts';

export type InstallStep =
  | {
      type: 'download';

      file: string;
      url: string;
      size: number;
    }
  | {
      type: 'unzip';

      file: string;
      location: string;
      keep: string[] | null;
    }
  | {
      type: 'remove';

      location: string;
    };

export type Artifact = {
  platform: {
    os: 'linux' | 'windows' | 'macos' | 'android';
    arch: 'amd64' | 'arm64';
    libc: 'glibc' | 'musl' | null;
    cpu_level: number | null;
  } | null;
  runtime:
    | { type: 'java'; version: number; recommended_flags: string[] | null }
    | { type: 'native'; min_glibc: string | null; required_libs: string[] | null }
    | { type: 'python'; version: string; min_glibc: string | null; required_libs: string[] | null }
    | { type: 'php'; version: string };
  launch: { args: string[]; env: Record<string, string> | null } | null;
  eula_required: boolean;
  installation: InstallStep[][];
};

export type Build = {
  uuid: string;
  version_id: string | null;
  project_version_id: string | null;
  bedrock_version_id: string | null;
  software: string;
  channel: 'recommended' | 'stable' | 'beta' | 'alpha' | 'experimental';
  name: string;
  artifacts: Artifact[];
  changes: string[];
  created: string | null;
};

type ApiGetBuildsOptions = {
  page: number;
  perPage: number;
  search?: string;
};

export default async function apiGetBuilds(
  software: string,
  version: string,
  { page, perPage, search }: ApiGetBuildsOptions,
): Promise<Paginated<Build>> {
  const { data } = await axios.get<{ builds: Paginated<Build> }>(
    `${BASE_URL}/api/v4/builds/software/${software.toLowerCase()}/versions/${encodeURIComponent(version)}/builds`,
    { params: { page, per_page: perPage, search } },
  );

  return data.builds;
}
