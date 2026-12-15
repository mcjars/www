import { CheckIcon, ChevronRightIcon, LoaderCircle, PlusIcon, XIcon } from 'lucide-react';
import { useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import apiPostUserIniteAccept from '~/api/user/invite/accept.ts';
import apiPostUserIniteDecline from '~/api/user/invite/decline.ts';
import apiCreateUserOrganization from '~/api/user/organization/create.ts';
import apiGetUserOrganizations, { Organization } from '~/api/user/organizations.ts';
import { Badge } from '~/components/ui/badge.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Input } from '~/components/ui/input.tsx';
import { useAuth } from '~/hooks/use-auth.tsx';
import { useToast } from '~/hooks/use-toast.ts';
import { createMutator } from '~/lib/mutator.ts';

function OrganizationCard({ organization, role }: { organization: Organization; role: string }) {
  return (
    <Link to={`/organizations/${organization.id}`} className={'group'}>
      <Card className={'p-4 h-full flex flex-row items-center gap-3 transition-colors group-hover:border-primary/60'}>
        <img src={organization.icon ?? ''} alt={'Logo'} className={'h-12 w-12 rounded-lg shrink-0'} />

        <div className={'flex flex-col min-w-0 flex-1'}>
          <h2 className={'text-lg font-semibold flex flex-row items-center gap-1.5 truncate'}>
            {organization.name}
            {organization.verified && <CheckIcon size={14} className={'text-blue-400 shrink-0'} />}
          </h2>
          <p className={'text-xs text-muted-foreground truncate'}>
            {role} · @{organization.owner.login}
          </p>
          {organization.types.length > 0 && (
            <div className={'flex flex-row flex-wrap gap-1 mt-1'}>
              {organization.types.slice(0, 4).map((type) => (
                <Badge key={type} variant={'secondary'} className={'text-[10px] px-1.5 py-0'}>
                  {type}
                </Badge>
              ))}
              {organization.types.length > 4 && (
                <span className={'text-[10px] text-muted-foreground'}>+{organization.types.length - 4}</span>
              )}
            </div>
          )}
        </div>

        <ChevronRightIcon className={'w-5 h-5 text-muted-foreground shrink-0 group-hover:text-foreground'} />
      </Card>
    </Link>
  );
}

export default function PageOrganizations() {
  const [name, setName] = useState('');
  const [loading, setLoading] = useState(false);
  const [me] = useAuth();
  const navigate = useNavigate();

  const queryClient = useQueryClient();
  const { data: organizations } = useQuery({ queryKey: ['organizations'], queryFn: () => apiGetUserOrganizations() });
  const mutate = createMutator<NonNullable<typeof organizations>>(queryClient, ['organizations']);

  const { toast, toastError } = useToast();

  if (!organizations)
    return (
      <div className={'w-full mt-8 flex flex-row items-center justify-center'}>
        <LoaderCircle className={'animate-spin'} />
      </div>
    );

  const respondToInvite = (organization: Organization, accept: boolean) => {
    setLoading(true);

    const t = toast({
      title: accept ? 'Accepting Organization Invite...' : 'Declining Organization Invite...',
      description: `${accept ? 'Accepting' : 'Declining'} invite to ${organization.name}.`,
    });

    (accept ? apiPostUserIniteAccept : apiPostUserIniteDecline)(organization.id)
      .then(() => {
        t.update(
          toast({
            title: accept ? 'Organization Invite Accepted' : 'Organization Invite Declined',
            description: `You have ${accept ? 'accepted' : 'declined'} the invite to ${organization.name}.`,
          }),
        );

        mutate();
      })
      .catch((error) => {
        t.update(
          toastError({
            title: accept ? 'Failed to Accept Organization Invite' : 'Failed to Decline Organization Invite',
            variant: 'destructive',
            error,
          }),
        );
      })
      .finally(() => setLoading(false));
  };

  return (
    <div className={'w-full pb-4 flex flex-col gap-4'}>
      {organizations.invites.length > 0 && (
        <section className={'flex flex-col gap-2'}>
          <h1 className={'text-2xl font-semibold'}>Pending Invites</h1>

          {organizations.invites.map((organization) => (
            <Card key={organization.id} className={'p-4 flex flex-row items-center justify-between gap-2'}>
              <div className={'flex flex-row items-center gap-3 min-w-0'}>
                <img src={organization.icon ?? ''} alt={'Logo'} className={'h-12 w-12 rounded-lg shrink-0'} />
                <div className={'flex flex-col min-w-0'}>
                  <h2 className={'text-lg font-semibold truncate'}>{organization.name}</h2>
                  <p className={'text-xs text-muted-foreground'}>Invited by @{organization.owner.login}</p>
                </div>
              </div>

              <div className={'flex flex-row items-center gap-2'}>
                <Button disabled={loading} onClick={() => respondToInvite(organization, true)}>
                  <CheckIcon className={'w-4 h-4'} />
                  <span className={'hidden md:inline'}>Accept</span>
                </Button>
                <Button disabled={loading} variant={'destructive'} onClick={() => respondToInvite(organization, false)}>
                  <XIcon className={'w-4 h-4'} />
                  <span className={'hidden md:inline'}>Decline</span>
                </Button>
              </div>
            </Card>
          ))}
        </section>
      )}

      <section className={'flex flex-col gap-2'}>
        <div className={'flex flex-row flex-wrap items-center justify-between gap-2'}>
          <h1 className={'text-2xl font-semibold'}>Organizations</h1>

          {!organizations.owned.length && (
            <form
              className={'flex flex-row gap-2'}
              onSubmit={(e) => {
                e.preventDefault();

                setLoading(true);

                const t = toast({
                  title: 'Creating Organization...',
                  description: `Creating ${name}.`,
                });

                apiCreateUserOrganization({ name })
                  .then(() => {
                    t.update(
                      toast({
                        title: 'Organization Created',
                        description: `${name} has been created.`,
                      }),
                    );

                    setName('');
                    void queryClient
                      .fetchQuery({ queryKey: ['organizations'], queryFn: () => apiGetUserOrganizations() })
                      .then((data) => {
                        const created = data.owned.find((entry) => entry.owner.id === me?.id);
                        if (created) navigate(`/organizations/${created.id}`);
                      });
                  })
                  .catch((error) => {
                    t.update(
                      toastError({
                        title: 'Failed to Create Organization',
                        error,
                      }),
                    );
                  })
                  .finally(() => setLoading(false));
              }}
            >
              <Input placeholder={'Name'} value={name} onChange={(e) => setName(e.target.value)} disabled={loading} />

              <Button type={'submit'} disabled={loading || !name}>
                <PlusIcon className={'w-4 h-4'} />
                <span className={'hidden md:inline'}>Create Organization</span>
              </Button>
            </form>
          )}
        </div>

        {!organizations.owned.length && !organizations.member.length ? (
          <Card className={'p-6'}>
            <p className={'text-sm text-muted-foreground'}>
              You are not part of any organization yet. Create one to get API keys and track how your integration uses
              MCJars, or ask an organization owner to invite you.
            </p>
          </Card>
        ) : (
          <div className={'grid gap-2 grid-cols-1 md:grid-cols-2 xl:grid-cols-3'}>
            {organizations.owned.map((organization) => (
              <OrganizationCard key={organization.id} organization={organization} role={'Owner'} />
            ))}
            {organizations.member.map((organization) => (
              <OrganizationCard key={organization.id} organization={organization} role={'Member'} />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
