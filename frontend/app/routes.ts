import { type RouteConfig, index, route } from '@react-router/dev/routes';

export default [
  index('pages/index.tsx'),
  route('configs', 'pages/config.tsx'),
  route('lookup', 'pages/lookup.tsx'),
  route('ai', 'pages/ai.tsx'),
  route('job-status', 'pages/job-status.tsx'),
  route('organizations', 'pages/organizations.tsx'),
  route('organizations/:id', 'pages/organization.tsx'),
  route('admin', 'pages/admin.tsx'),
  route(':type/config', 'pages/{type}/config.tsx'),
  route(':type/versions', 'pages/{type}/versions.tsx'),
  route(':type/versions/:version', 'pages/{type}/version.tsx'),
  route(':type/statistics', 'pages/{type}/statistics.tsx'),
  route('*', 'pages/404.tsx'),
] satisfies RouteConfig;
