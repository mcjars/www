import { LoaderCircle, PlusIcon, TrashIcon } from 'lucide-react';
import { useState } from 'react';
import { useNavigate } from 'react-router';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import apiAddUserOrganizationSubuser from '~/api/user/organization/subusers/addSubuser.ts';
import apiDeleteUserOrganizationSubuser from '~/api/user/organization/subusers/deleteSubuser.ts';
import apiGetUserOrganizationSubusers from '~/api/user/organization/subusers/subusers.ts';
import { Organization } from '~/api/user/organizations.ts';
import UserTooltip from '~/components/user-tooltip.tsx';
import { Badge } from '~/components/ui/badge.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Input } from '~/components/ui/input.tsx';
import { useAuth } from '~/hooks/use-auth.tsx';
import { useToast } from '~/hooks/use-toast.ts';
import { createMutator } from '~/lib/mutator.ts';

type MembersSectionProps = {
  organization: Organization;
  asAdmin: boolean;
};

export default function MembersSection({ organization, asAdmin }: MembersSectionProps) {
  const [user, setUser] = useState('');
  const [loading, setLoading] = useState(false);
  const [me] = useAuth();
  const navigate = useNavigate();
  const { toast, toastError } = useToast();

  const queryClient = useQueryClient();
  const subusersKey = ['organization', organization.id, 'subusers'];
  const { data: subusers } = useQuery({
    queryKey: subusersKey,
    queryFn: () => apiGetUserOrganizationSubusers(organization.id),
  });
  const mutateSubusers = createMutator<NonNullable<typeof subusers>>(queryClient, subusersKey);

  const canManage = asAdmin || me?.id === organization.owner.id;

  return (
    <div className={'flex flex-col gap-2'}>
      <Card className={'p-3'}>
        <div className={'flex flex-row flex-wrap items-center justify-between gap-2'}>
          <form
            className={'flex flex-row items-center gap-2'}
            onSubmit={(e) => {
              e.preventDefault();

              setLoading(true);

              const t = toast({
                title: 'Adding Subuser...',
                description: `Adding @${user} to ${organization.name}.`,
              });

              apiAddUserOrganizationSubuser(organization.id, user.replace('@', ''))
                .then(() => {
                  t.update(
                    toast({
                      title: 'Subuser Added',
                      description: `@${user} has been invited to ${organization.name}.`,
                    }),
                  );

                  setUser('');
                  mutateSubusers();
                })
                .catch((error) => {
                  t.update(
                    toastError({
                      title: 'Failed to Add Subuser',
                      variant: 'destructive',
                      error,
                    }),
                  );
                })
                .finally(() => setLoading(false));
            }}
          >
            <Input
              placeholder={'User Handle (@user)'}
              className={'md:w-80'}
              value={user}
              onChange={(e) => setUser(e.target.value)}
              disabled={loading}
            />
            <Button disabled={loading || !user} type={'submit'}>
              <PlusIcon className={'w-4 h-4'} />
              Invite
            </Button>
          </form>

          <p className={'text-xs text-muted-foreground'}>
            Invited users show as pending until they accept from their organizations page.
          </p>
        </div>
      </Card>

      <Card className={'p-4 flex flex-row items-center gap-3'}>
        <img src={organization.owner.avatar ?? ''} alt={'Avatar'} className={'h-10 w-10 rounded-lg'} />
        <div className={'flex flex-col'}>
          <UserTooltip user={organization.owner}>
            <span className={'text-blue-400 cursor-pointer font-semibold'}>@{organization.owner.login}</span>
          </UserTooltip>
          <span className={'text-xs text-muted-foreground'}>Owner</span>
        </div>
      </Card>

      {!subusers ? (
        <Card className={'p-4 flex flex-row items-center justify-center'}>
          <LoaderCircle className={'animate-spin'} />
        </Card>
      ) : !subusers.length ? (
        <Card className={'p-4'}>
          <p className={'text-sm text-muted-foreground'}>There are no subusers.</p>
        </Card>
      ) : (
        subusers.map((subuser) => (
          <Card key={subuser.user.id} className={'p-4 flex flex-row items-center justify-between gap-2'}>
            <div className={'flex flex-row items-center gap-3 min-w-0'}>
              <img src={subuser.user.avatar ?? ''} alt={'Avatar'} className={'h-10 w-10 rounded-lg'} />
              <div className={'flex flex-col min-w-0'}>
                <span className={'flex flex-row items-center'}>
                  <UserTooltip user={subuser.user}>
                    <span className={'text-blue-400 cursor-pointer font-semibold truncate'}>@{subuser.user.login}</span>
                  </UserTooltip>
                  {subuser.pending && (
                    <Badge className={'ml-2'} variant={'destructive'}>
                      Pending
                    </Badge>
                  )}
                </span>
                <span className={'text-xs text-muted-foreground'}>
                  Added {new Date(subuser.created).toLocaleDateString()}
                </span>
              </div>
            </div>

            {(canManage || me?.id === subuser.user.id) && (
              <Button
                variant={'destructive'}
                size={'sm'}
                disabled={loading}
                onClick={() => {
                  setLoading(true);

                  const leaving = subuser.user.id === me?.id;
                  const t = toast({
                    title: leaving ? 'Leaving Organization...' : 'Removing Subuser...',
                    description: `Removing @${subuser.user.login} from ${organization.name}.`,
                  });

                  apiDeleteUserOrganizationSubuser(organization.id, subuser.user.login)
                    .then(() => {
                      t.update(
                        toast({
                          title: leaving ? 'Left Organization' : 'Subuser Removed',
                          description: `@${subuser.user.login} has been removed from ${organization.name}.`,
                        }),
                      );

                      if (leaving) {
                        void queryClient.invalidateQueries({ queryKey: ['organizations'] });
                        navigate('/organizations');

                        return;
                      }

                      mutateSubusers((current) => current?.filter((entry) => entry.user.id !== subuser.user.id), false);
                    })
                    .catch((error) => {
                      t.update(
                        toastError({
                          title: 'Failed to Remove Subuser',
                          variant: 'destructive',
                          error,
                        }),
                      );
                    })
                    .finally(() => setLoading(false));
                }}
              >
                <TrashIcon className={'w-4 h-4'} />
                <span className={'hidden md:inline'}>{subuser.user.id === me?.id ? 'Leave' : 'Remove'}</span>
              </Button>
            )}
          </Card>
        ))
      )}
    </div>
  );
}
