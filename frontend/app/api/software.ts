import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';

export type Software = {
  id: string;
  name: string;
  icon: string[];
  color: string;
  homepage: string;
  deprecated: boolean;
  experimental: boolean;
  kind: 'server' | 'server_bedrock' | 'proxy' | 'proxy_bedrock' | 'limbo';
  runtime: 'java' | 'native' | 'python' | 'php';
  description: string;
  builds: number;
  versions: {
    minecraft: number;
    project: number;
    bedrock: number;
  };
};

export default async function apiGetSoftware(): Promise<Software[]> {
  const { data } = await axios.get<{ software: Software[] }>(`${BASE_URL}/api/v4/builds/software`);

  return data.software;
}
