export const BASE_URL = typeof window === 'undefined' ? '' : (localStorage.getItem('api_url') ?? '');

export type Paginated<T> = {
  total: number;
  per_page: number;
  page: number;
  data: T[];
};
