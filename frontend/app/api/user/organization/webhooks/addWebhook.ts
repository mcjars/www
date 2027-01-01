import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';
import { WebhookData } from '~/api/user/admin/webhook/create.ts';

export default async function apiAddUserOrganizationWebhook(
  organization: number,
  data: Omit<WebhookData, 'organization'>,
): Promise<number> {
  const { data: response } = await axios.post<{
    id: number;
  }>(`${BASE_URL}/api/user/organizations/${organization}/webhooks`, data, {
    withCredentials: true,
  });

  return response.id;
}
