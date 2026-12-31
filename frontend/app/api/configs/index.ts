import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';

export type ConfigItem = {
  uuid: string;
  software: string;
  used_by: string[];
  format: string;
  location: string;
  builds: number;
  values: number;
};

export default async function apiGetConfigs(): Promise<ConfigItem[]> {
  const { data } = await axios.get<{ configs: ConfigItem[] }>(`${BASE_URL}/api/v4/configs`);

  return data.configs;
}
