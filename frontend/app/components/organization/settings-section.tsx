import { RefreshCwIcon, SaveIcon, TrashIcon } from 'lucide-react';
import { useState } from 'react';
import { useNavigate } from 'react-router';
import { useQuery } from '@tanstack/react-query';
import apiGetTypes from '~/api/types.ts';
import apiDeleteUserOrganization from '~/api/user/organization/delete.ts';
import apiPatchUserOrganization from '~/api/user/organization/patch.ts';
import apiPostUserOrganizationUpdateBuildData from '~/api/user/organization/updateBuildData.ts';
import { Organization } from '~/api/user/organizations.ts';
import OrganizationTypesInput from '~/components/organization-types-input.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Input } from '~/components/ui/input.tsx';
import { Label } from '~/components/ui/label.tsx';
import { Switch } from '~/components/ui/switch.tsx';
import { useAuth } from '~/hooks/use-auth.tsx';
import { useToast } from '~/hooks/use-toast.ts';

type SettingsSectionProps = {
  organization: Organization;
  asAdmin: boolean;
  updateOrganization: (data: Partial<Organization>) => void;
  refetchOrganization: () => void;
};

export default function SettingsSection({
  organization,
  asAdmin,
  updateOrganization,
  refetchOrganization,
}: SettingsSectionProps) {
  const [loading, setLoading] = useState(false);
  const [confirmName, setConfirmName] = useState('');
  const [me] = useAuth();
  const navigate = useNavigate();
  const { toast, toastError } = useToast();

  const { data: rawTypes } = useQuery({ queryKey: ['types'], queryFn: () => apiGetTypes() });
  const types = Object.values(rawTypes ?? {})
    .flat()
    .map((type) => type.identifier);

  const [editData, setEditData] = useState({
    name: organization.name,
    owner: organization.owner.login,
    types: organization.types,
    public: organization.public,
    verified: organization.verified,
  });

  const isOwner = me?.id === organization.owner.id;
  const canDelete = asAdmin || (isOwner && !organization.verified);
  const owner = editData.owner.replace('@', '');

  return (
    <div className={'flex flex-col gap-2'}>
      <Card className={'p-4'}>
        <h2 className={'text-lg font-semibold mb-3'}>General</h2>

        <form
          className={'grid grid-cols-1 md:grid-cols-2 gap-4'}
          onSubmit={(e) => {
            e.preventDefault();

            setLoading(true);

            const t = toast({
              title: 'Updating Organization...',
              description: `Updating settings for ${organization.name}.`,
            });

            apiPatchUserOrganization(organization.id, {
              name: editData.name === organization.name ? undefined : editData.name,
              owner: owner === organization.owner.login ? undefined : owner,
              types:
                editData.types.filter(Boolean).join(',') === organization.types.join(',')
                  ? undefined
                  : editData.types.filter(Boolean),
              public: editData.public === organization.public ? undefined : editData.public,
              verified: !asAdmin || editData.verified === organization.verified ? undefined : editData.verified,
            })
              .then(() => {
                t.update(
                  toast({
                    title: 'Organization Updated',
                    description: 'Organization settings have been updated.',
                  }),
                );

                if (owner !== organization.owner.login) {
                  refetchOrganization();
                  if (!asAdmin) navigate('/organizations');

                  return;
                }

                updateOrganization({
                  name: editData.name,
                  types: editData.types.filter(Boolean),
                  public: editData.public,
                  ...(asAdmin ? { verified: editData.verified } : {}),
                });
              })
              .catch((error) => {
                t.update(
                  toastError({
                    title: 'Failed to Update Organization',
                    error,
                  }),
                );
              })
              .finally(() => setLoading(false));
          }}
        >
          <span className={'flex flex-col gap-2'}>
            <Label htmlFor={'organization.name'}>Name</Label>
            <Input
              id={'organization.name'}
              disabled={loading}
              placeholder={'Organization Name'}
              value={editData.name}
              autoComplete={'off'}
              onChange={(e) => setEditData({ ...editData, name: e.target.value })}
            />
          </span>
          <span className={'flex flex-col gap-2'}>
            <Label htmlFor={'organization.owner'}>Owner</Label>
            <Input
              id={'organization.owner'}
              disabled={loading || (!isOwner && !asAdmin)}
              placeholder={'Owner (@user)'}
              value={editData.owner}
              autoComplete={'off'}
              onChange={(e) => setEditData({ ...editData, owner: e.target.value })}
            />
            <p className={'text-xs text-muted-foreground'}>
              Transferring ownership removes your owner access. The new owner must not already own an organization.
            </p>
          </span>
          <span className={'flex flex-col gap-2 col-span-full'}>
            <Label>Server Types</Label>
            <OrganizationTypesInput
              value={editData.types}
              onChange={(types) => setEditData({ ...editData, types })}
              types={types}
              disabled={loading}
            />
          </span>
          <span className={'flex flex-row items-center justify-between gap-4 rounded-lg border p-3'}>
            <span className={'flex flex-col'}>
              <Label htmlFor={'organization.public'}>Public</Label>
              <span className={'text-xs text-muted-foreground'}>Only verified organizations can be public.</span>
            </span>
            <Switch
              id={'organization.public'}
              disabled={loading || !(asAdmin ? editData.verified : organization.verified)}
              checked={editData.public}
              onCheckedChange={(checked) => setEditData({ ...editData, public: checked })}
            />
          </span>
          {asAdmin && (
            <span className={'flex flex-row items-center justify-between gap-4 rounded-lg border p-3'}>
              <span className={'flex flex-col'}>
                <Label htmlFor={'organization.verified'}>Verified</Label>
                <span className={'text-xs text-muted-foreground'}>
                  Exempt from ratelimiting, with a raised daily bandwidth allowance.
                </span>
              </span>
              <Switch
                id={'organization.verified'}
                disabled={loading}
                checked={editData.verified}
                onCheckedChange={(checked) => setEditData({ ...editData, verified: checked })}
              />
            </span>
          )}

          <div className={'col-span-full flex flex-row justify-end'}>
            <Button type={'submit'} disabled={loading}>
              <SaveIcon className={'w-4 h-4'} />
              Save
            </Button>
          </div>
        </form>
      </Card>

      {organization.verified && (
        <Card className={'p-4 flex flex-col md:flex-row md:items-center justify-between gap-2'}>
          <div className={'flex flex-col'}>
            <h2 className={'text-lg font-semibold'}>Update Build Data</h2>
            <p className={'text-sm text-muted-foreground'}>
              Trigger an immediate refresh of the mcjars build data. This can be done up to 2 times per 24 hours.
            </p>
          </div>

          <Button
            variant={'outline'}
            disabled={loading}
            className={'shrink-0'}
            onClick={() => {
              setLoading(true);

              const t = toast({
                title: 'Requesting Build Data Update...',
                description: 'Requesting a build data update.',
              });

              apiPostUserOrganizationUpdateBuildData(organization.id)
                .then(() => {
                  t.update(
                    toast({
                      title: 'Build Data Update Requested',
                      description: 'A build data update has been requested.',
                    }),
                  );

                  navigate('/job-status');
                })
                .catch((error) => {
                  t.update(
                    toastError({
                      title: 'Failed to Request Build Data Update',
                      variant: 'destructive',
                      error,
                    }),
                  );
                })
                .finally(() => setLoading(false));
            }}
          >
            <RefreshCwIcon className={'w-4 h-4'} />
            Update Build Data
          </Button>
        </Card>
      )}

      <Card className={'p-4 border-red-500/50'}>
        <h2 className={'text-lg font-semibold text-red-400'}>Delete Organization</h2>
        <p className={'text-sm text-muted-foreground mb-3'}>
          {canDelete
            ? 'This is irreversible and deletes all data associated with this organization. Type the organization name to confirm.'
            : organization.verified
              ? 'Verified organizations can only be deleted by an administrator.'
              : 'Only the owner can delete this organization.'}
        </p>

        {canDelete && (
          <form
            className={'flex flex-row items-center gap-2'}
            onSubmit={(e) => {
              e.preventDefault();

              setLoading(true);

              apiDeleteUserOrganization(organization.id)
                .then(() => {
                  toast({
                    title: 'Organization Deleted',
                    description: `${organization.name} has been deleted.`,
                  });

                  refetchOrganization();
                  navigate(asAdmin ? '/admin?section=organizations' : '/organizations');
                })
                .catch((error) => {
                  toastError({
                    title: 'Failed to Delete Organization',
                    error,
                  });
                })
                .finally(() => setLoading(false));
            }}
          >
            <Input
              className={'md:w-80'}
              placeholder={organization.name}
              disabled={loading}
              value={confirmName}
              onChange={(e) => setConfirmName(e.target.value)}
            />
            <Button type={'submit'} variant={'destructive'} disabled={loading || confirmName !== organization.name}>
              <TrashIcon className={'w-4 h-4'} />
              Delete
            </Button>
          </form>
        )}
      </Card>
    </div>
  );
}
