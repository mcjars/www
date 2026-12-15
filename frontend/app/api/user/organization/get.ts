import axios from 'axios';
import { BASE_URL } from '~/api/index.ts';
import { Organization } from '~/api/user/organizations.ts';

export default async function apiGetUserOrganization(organization: number): Promise<Organization> {
  const { data } = await axios.get<{
    organization: Organization;
  }>(`${BASE_URL}/api/user/organizations/${organization}`, {
    withCredentials: true,
  });

  return data.organization;
}
