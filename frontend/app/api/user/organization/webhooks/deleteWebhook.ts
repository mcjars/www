import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';

export default async function apiDeleteUserOrganizationWebhook(organization: number, webhook: number): Promise<void> {
  await axios.delete(`${BASE_URL}/api/user/organizations/${organization}/webhooks/${webhook}`, {
    withCredentials: true,
  });
}
