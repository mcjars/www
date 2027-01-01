import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';
import { Webhook } from '~/api/user/admin/webhooks.ts';

export default async function apiGetUserOrganizationWebhooks(organization: number): Promise<Webhook[]> {
  const { data } = await axios.get<{
    webhooks: Webhook[];
  }>(`${BASE_URL}/api/user/organizations/${organization}/webhooks`, {
    withCredentials: true,
  });

  return data.webhooks;
}
