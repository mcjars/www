import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';

export type BuildConfigItem = {
  config_uuid: string;
  value_uuid: string;
  location: string;
  software: string;
  format: string;
  value: string;
};

export default async function apiGetBuildConfigs(build: string): Promise<BuildConfigItem[]> {
  const { data } = await axios.get<{ configs: BuildConfigItem[] }>(`${BASE_URL}/api/v4/builds/${build}/configs`);

  return data.configs;
}
