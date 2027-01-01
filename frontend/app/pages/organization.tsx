import clsx from 'clsx';
import {
  ActivityIcon,
  ArrowLeftIcon,
  CheckIcon,
  CodeIcon,
  KeyRoundIcon,
  SettingsIcon,
  ShieldIcon,
  UsersIcon,
  WebhookIcon,
} from 'lucide-react';
import { useCallback, useRef } from 'react';
import { Link, useParams, useSearchParams } from 'react-router';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import apiGetUserOrganization from '~/api/user/organization/get.ts';
import apiPostUserOrganizationIcon from '~/api/user/organization/icon.ts';
import apiGetUserOrganizations, { Organization } from '~/api/user/organizations.ts';
import ApiKeysSection from '~/components/organization/api-keys-section.tsx';
import MembersSection from '~/components/organization/members-section.tsx';
import SettingsSection from '~/components/organization/settings-section.tsx';
import UsageSection from '~/components/organization/usage-section.tsx';
import WebhooksSection from '~/components/organization/webhooks-section.tsx';
import UserTooltip from '~/components/user-tooltip.tsx';
import { Badge } from '~/components/ui/badge.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Skeleton } from '~/components/ui/skeleton.tsx';
import { useAuth } from '~/hooks/use-auth.tsx';
import { useToast } from '~/hooks/use-toast.ts';
import { createMutator } from '~/lib/mutator.ts';

const SECTIONS = [
  { id: 'usage', label: 'Usage', icon: ActivityIcon },
  { id: 'members', label: 'Members', icon: UsersIcon },
  { id: 'api-keys', label: 'API Keys', icon: CodeIcon },
  { id: 'webhooks', label: 'Webhooks', icon: WebhookIcon },
  { id: 'settings', label: 'Settings', icon: SettingsIcon },
] as const;

export default function PageOrganization() {
  const { id = '' } = useParams<{ id: string }>();
  const organizationId = Number(id);

  const [me, , isUserLoading] = useAuth();
  const inputRef = useRef<HTMLInputElement>(null);
  const { toast, toastError } = useToast();
  const queryClient = useQueryClient();

  const [searchParams, setSearchParams] = useSearchParams();
  const setParams = useCallback(
    (updates: Record<string, string | number | null | undefined>) => {
      setSearchParams(
        (prev) => {
          const params = new URLSearchParams(prev);

          for (const [name, value] of Object.entries(updates)) {
            if (value === null || value === undefined || value === '') params.delete(name);
            else params.set(name, String(value));
          }

          return params;
        },
        { replace: true, preventScrollReset: true },
      );
    },
    [setSearchParams],
  );

  const organizationKey = ['organization', organizationId];
  const {
    data: organization,
    isLoading,
    error,
  } = useQuery({
    queryKey: organizationKey,
    queryFn: () => apiGetUserOrganization(organizationId),
    enabled: Boolean(me) && Number.isInteger(organizationId) && organizationId > 0,
    retry: false,
  });
  const mutateOrganization = createMutator<Organization>(queryClient, organizationKey);

  const { data: organizations } = useQuery({
    queryKey: ['organizations'],
    queryFn: () => apiGetUserOrganizations(),
    enabled: Boolean(me),
  });

  const refetchOrganization = () => {
    mutateOrganization();
    void queryClient.invalidateQueries({ queryKey: ['organizations'] });
    void queryClient.invalidateQueries({ queryKey: ['admin', 'organizations'] });
  };

  const updateOrganization = (data: Partial<Organization>) => {
    mutateOrganization((current) => current && { ...current, ...data }, false);
    void queryClient.invalidateQueries({ queryKey: ['organizations'] });
    void queryClient.invalidateQueries({ queryKey: ['admin', 'organizations'] });
  };

  if (isUserLoading || (isLoading && me)) {
    return (
      <div className={'w-full flex flex-col gap-2'}>
        <Skeleton className={'w-full h-20 rounded-xl'} />
        <Skeleton className={'w-full h-10 rounded-xl'} />
        <Skeleton className={'w-full h-80 rounded-xl'} />
      </div>
    );
  }

  if (!me || !organization || error) {
    return (
      <Card className={'p-6 flex flex-col items-center justify-center'}>
        <KeyRoundIcon className={'w-10 h-10 text-muted-foreground mb-2'} />
        <h1 className={'text-xl font-semibold'}>Organization not found</h1>
        <p className={'text-sm text-muted-foreground mb-4'}>
          {me ? 'It does not exist or you are not a member of it.' : 'You need to be logged in to view this.'}
        </p>
        <Button asChild variant={'outline'}>
          <Link to={'/organizations'}>Back to organizations</Link>
        </Button>
      </Card>
    );
  }

  const isMember =
    me.id === organization.owner.id || Boolean(organizations?.member.some((entry) => entry.id === organization.id));
  const asAdmin = Boolean(me.admin) && organizations !== undefined && !isMember;

  const sections = SECTIONS.filter((entry) => entry.id !== 'api-keys' || !asAdmin);
  const section = sections.find((entry) => entry.id === searchParams.get('section')) ?? sections[0];

  return (
    <div className={'w-full flex flex-col gap-2 pb-4'}>
      <input
        type={'file'}
        accept={'image/*'}
        hidden
        ref={inputRef}
        onChange={(e) => {
          const file = e.target.files?.[0];
          if (!file) return;

          const t = toast({
            title: 'Updating Organization Icon...',
            description: `Updating the icon for ${organization.name}.`,
          });

          apiPostUserOrganizationIcon(organization.id, file)
            .then((icon) => {
              t.update(
                toast({
                  title: 'Organization Icon Updated',
                  description: `The icon for ${organization.name} has been updated.`,
                }),
              );

              updateOrganization({ icon });
            })
            .catch((error) => {
              t.update(
                toastError({
                  title: 'Failed to Update Organization Icon',
                  variant: 'destructive',
                  error,
                }),
              );
            });
        }}
      />

      <Link
        to={asAdmin ? '/admin?section=organizations' : '/organizations'}
        className={'text-sm text-muted-foreground hover:text-foreground flex flex-row items-center w-fit'}
      >
        <ArrowLeftIcon size={14} className={'mr-1'} />
        {asAdmin ? 'All organizations' : 'Organizations'}
      </Link>

      <Card className={'p-4 flex flex-row flex-wrap items-center justify-between gap-3'}>
        <div className={'flex flex-row items-center gap-3 min-w-0'}>
          <img
            src={organization.icon ?? ''}
            alt={'Logo'}
            title={asAdmin ? undefined : 'Change icon'}
            className={clsx('h-14 w-14 rounded-lg shrink-0', !asAdmin && 'hover:opacity-85 cursor-pointer')}
            onClick={asAdmin ? undefined : () => inputRef.current?.click()}
          />
          <div className={'flex flex-col min-w-0'}>
            <h1 className={'text-2xl font-semibold flex flex-row items-center gap-2 truncate'}>
              {organization.name}
              {organization.verified && (
                <Badge className={'bg-blue-500 hover:bg-blue-400'}>
                  <CheckIcon size={12} className={'mr-1'} />
                  Verified
                </Badge>
              )}
              {organization.public && <Badge variant={'secondary'}>Public</Badge>}
            </h1>
            <p className={'text-sm text-muted-foreground flex flex-row flex-wrap items-center gap-1'}>
              Owned by
              <UserTooltip user={organization.owner}>
                <span className={'text-blue-400 cursor-pointer'}>@{organization.owner.login}</span>
              </UserTooltip>
              · created {new Date(organization.created).toLocaleDateString()}
            </p>
          </div>
        </div>

        {asAdmin && (
          <Badge variant={'destructive'} className={'flex flex-row items-center'}>
            <ShieldIcon size={12} className={'mr-1'} />
            Viewing as administrator
          </Badge>
        )}
      </Card>

      <div className={'flex flex-row flex-wrap gap-1'}>
        {sections.map((entry) => (
          <Button
            key={entry.id}
            variant={section.id === entry.id ? 'default' : 'secondary'}
            size={'sm'}
            onClick={() => setParams({ section: entry.id === 'usage' ? null : entry.id })}
          >
            <entry.icon size={16} />
            {entry.label}
          </Button>
        ))}
      </div>

      {section.id === 'usage' && (
        <UsageSection organization={organization} searchParams={searchParams} setParams={setParams} />
      )}
      {section.id === 'members' && <MembersSection organization={organization} asAdmin={asAdmin} />}
      {section.id === 'api-keys' && <ApiKeysSection organization={organization} />}
      {section.id === 'webhooks' && <WebhooksSection organization={organization} />}
      {section.id === 'settings' && (
        <SettingsSection
          key={organization.id}
          organization={organization}
          asAdmin={asAdmin}
          updateOrganization={updateOrganization}
          refetchOrganization={refetchOrganization}
        />
      )}
    </div>
  );
}
