import axios from 'axios';
import { Build } from '~/api/builds/index.ts';
import { BASE_URL } from '~/api/index.ts';
import { Version } from '~/api/versions.ts';

export default async function apiGetVersion(
  software: string,
  version: string,
): Promise<Omit<Version, 'latest'> & { latest: Build }> {
  const { data } = await axios.get<{ version: Omit<Version, 'latest'> & { latest: Build } }>(
    `${BASE_URL}/api/v4/builds/software/${software.toLowerCase()}/versions/${encodeURIComponent(version)}`,
  );

  return data.version;
}
