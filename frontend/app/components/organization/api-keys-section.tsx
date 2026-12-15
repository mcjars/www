import { CodeIcon, LoaderCircle, PlusIcon, TrashIcon } from 'lucide-react';
import { useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import apiAddUserOrganizationApiKey from '~/api/user/organization/api-keys/addApiKey.ts';
import apiGetUserOrganizationApiKeys from '~/api/user/organization/api-keys/apiKeys.ts';
import apiDeleteUserOrganizationApiKey from '~/api/user/organization/api-keys/deleteApiKey.ts';
import { Organization } from '~/api/user/organizations.ts';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Dialog, DialogContent, DialogTitle } from '~/components/ui/dialog.tsx';
import { Input } from '~/components/ui/input.tsx';
import { useToast } from '~/hooks/use-toast.ts';
import { createMutator } from '~/lib/mutator.ts';

export default function ApiKeysSection({ organization }: { organization: Organization }) {
  const [name, setName] = useState('');
  const [key, setKey] = useState('');
  const [loading, setLoading] = useState(false);
  const { toast, toastError } = useToast();

  const queryClient = useQueryClient();
  const apiKeysKey = ['organization', organization.id, 'apiKeys'];
  const { data: apiKeys } = useQuery({
    queryKey: apiKeysKey,
    queryFn: () => apiGetUserOrganizationApiKeys(organization.id),
  });
  const mutateApiKeys = createMutator<NonNullable<typeof apiKeys>>(queryClient, apiKeysKey);

  return (
    <div className={'flex flex-col gap-2'}>
      <Dialog open={key !== ''} onOpenChange={(open) => !open && setKey('')}>
        <DialogContent className={'md:min-w-160'}>
          <DialogTitle>API Key Created</DialogTitle>
          Copy this key and store it somewhere safe. It will not be shown again.
          <code className={'text-sm font-mono border p-4 rounded-lg w-fit break-all select-all'}>{key}</code>
        </DialogContent>
      </Dialog>

      <Card className={'p-3'}>
        <div className={'flex flex-row flex-wrap items-center justify-between gap-2'}>
          <form
            className={'flex flex-row items-center gap-2'}
            onSubmit={(e) => {
              e.preventDefault();

              setLoading(true);

              const t = toast({
                title: 'Adding API Key...',
                description: `Adding key to ${organization.name}.`,
              });

              apiAddUserOrganizationApiKey(organization.id, name)
                .then((key) => {
                  t.update(
                    toast({
                      title: 'API Key Added',
                      description: `Key has been added to ${organization.name}.`,
                    }),
                  );

                  setKey(key);
                  setName('');
                  mutateApiKeys();
                })
                .catch((error) => {
                  t.update(
                    toastError({
                      title: 'Failed to Add API Key',
                      variant: 'destructive',
                      error,
                    }),
                  );
                })
                .finally(() => setLoading(false));
            }}
          >
            <Input
              placeholder={'Key Name'}
              className={'md:w-80'}
              value={name}
              onChange={(e) => setName(e.target.value)}
              disabled={loading}
            />
            <Button disabled={loading || !name} type={'submit'}>
              <PlusIcon className={'w-4 h-4'} />
              Create Key
            </Button>
          </form>

          <p className={'text-xs text-muted-foreground'}>
            Send keys in the <code>Authorization</code> header to attribute requests to this organization.
          </p>
        </div>
      </Card>

      {!apiKeys ? (
        <Card className={'p-4 flex flex-row items-center justify-center'}>
          <LoaderCircle className={'animate-spin'} />
        </Card>
      ) : !apiKeys.length ? (
        <Card className={'p-4'}>
          <p className={'text-sm text-muted-foreground'}>There are no API keys.</p>
        </Card>
      ) : (
        apiKeys.map((apiKey) => (
          <Card key={apiKey.id} className={'p-4 flex flex-row items-center justify-between gap-2'}>
            <div className={'flex flex-row items-center gap-3 min-w-0'}>
              <CodeIcon className={'w-6 h-6 text-muted-foreground shrink-0'} />
              <div className={'flex flex-col min-w-0'}>
                <span className={'font-semibold truncate'}>{apiKey.name}</span>
                <span className={'text-xs text-muted-foreground'}>
                  Created {new Date(apiKey.created).toLocaleDateString()}
                </span>
              </div>
            </div>

            <Button
              variant={'destructive'}
              size={'sm'}
              disabled={loading}
              onClick={() => {
                setLoading(true);

                const t = toast({
                  title: 'Deleting API Key...',
                  description: `Deleting ${apiKey.name} from ${organization.name}.`,
                });

                apiDeleteUserOrganizationApiKey(organization.id, apiKey.id)
                  .then(() => {
                    t.update(
                      toast({
                        title: 'API Key Deleted',
                        description: `${apiKey.name} has been deleted from ${organization.name}.`,
                      }),
                    );

                    mutateApiKeys((keys) => keys?.filter((k) => k.id !== apiKey.id), false);
                  })
                  .catch((error) => {
                    t.update(
                      toastError({
                        title: 'Failed to Delete API Key',
                        variant: 'destructive',
                        error,
                      }),
                    );
                  })
                  .finally(() => setLoading(false));
              }}
            >
              <TrashIcon className={'w-4 h-4'} />
              <span className={'hidden md:inline'}>Delete</span>
            </Button>
          </Card>
        ))
      )}
    </div>
  );
}
