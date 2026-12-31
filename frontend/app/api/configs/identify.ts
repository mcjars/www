import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';

export type ConfigMatch = {
  config_uuid: string;
  value_uuid: string;
  location: string;
  software: string;
  format: string;
  value: string;
  similarity: number;
  found_in: {
    software: string;
    versions: string[];
    builds: number;
  }[];
};

export default async function apiPostConfigIdentify(
  file: File,
  rawConfig?: string,
): Promise<{
  formatted: string;
  matches: ConfigMatch[];
}> {
  const { data } = await axios.post<{ formatted: string; matches: ConfigMatch[] }>(
    `${BASE_URL}/api/v4/configs/identify`,
    {
      file: file.name.replace(/\(\d+\)/g, ''),
      config: rawConfig ?? (await file.text()),
    },
  );

  return data;
}
