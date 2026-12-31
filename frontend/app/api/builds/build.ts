import axios from 'axios';
import { Build } from '~/api/builds/index.ts';
import { BASE_URL } from '~/api/index.ts';

export default async function apiGetBuild(build: string): Promise<Build> {
  const { data } = await axios.get<{ build: Build }>(`${BASE_URL}/api/v4/builds/${build}`);

  return data.build;
}
