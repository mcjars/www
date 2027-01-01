import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';
import { Webhook } from '~/api/user/admin/webhooks.ts';

export type WebhookData = {
  organization: number | null;
  label: string | null;
  url: string;
  types: string[];
  typesMode: Webhook['types_mode'];
  enabled: boolean;
};

export default async function apiCreateUserAdminWebhook(data: WebhookData): Promise<number> {
  const { data: response } = await axios.post<{ id: number }>(`${BASE_URL}/api/user/admin/webhooks`, data, {
    withCredentials: true,
  });

  return response.id;
}
