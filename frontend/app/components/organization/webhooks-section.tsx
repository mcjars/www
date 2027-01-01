import { LoaderCircle, PlusIcon } from 'lucide-react';
import { useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import apiGetSoftware from '~/api/software.ts';
import apiGetUserOrganizationWebhooks from '~/api/user/organization/webhooks/webhooks.ts';
import { Organization } from '~/api/user/organizations.ts';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import WebhookDialog from '~/components/webhook-dialog.tsx';
import WebhookRow from '~/components/webhook-row.tsx';
import { createMutator } from '~/lib/mutator.ts';

const MAX_WEBHOOKS = 5;

export default function WebhooksSection({ organization }: { organization: Organization }) {
  const [creating, setCreating] = useState(false);

  const queryClient = useQueryClient();
  const webhooksKey = ['organization', organization.id, 'webhooks'];
  const { data: webhooks } = useQuery({
    queryKey: webhooksKey,
    queryFn: () => apiGetUserOrganizationWebhooks(organization.id),
  });
  const mutateWebhooks = createMutator<NonNullable<typeof webhooks>>(queryClient, webhooksKey);

  const { data: software } = useQuery({ queryKey: ['software'], queryFn: () => apiGetSoftware() });
  const types = (software ?? []).map(({ id }) => id.toUpperCase());

  return (
    <div className={'flex flex-col'}>
      <WebhookDialog
        open={creating}
        onOpenChange={setCreating}
        types={types}
        owner={organization}
        onSaved={() => mutateWebhooks()}
      />

      <Card className={'p-3 mb-2'}>
        <div className={'flex flex-row flex-wrap items-center justify-between gap-2'}>
          <Button
            disabled={!organization.verified || !webhooks || webhooks.length >= MAX_WEBHOOKS}
            onClick={() => setCreating(true)}
          >
            <PlusIcon className={'w-4 h-4'} />
            Create Webhook
          </Button>

          <p className={'text-xs text-muted-foreground'}>
            {organization.verified
              ? `Discord webhooks notified of new builds. ${webhooks?.length ?? 0} of ${MAX_WEBHOOKS} used.`
              : 'Only verified organizations can create and edit webhooks.'}
          </p>
        </div>
      </Card>

      {!webhooks ? (
        <Card className={'p-4 flex flex-row items-center justify-center'}>
          <LoaderCircle className={'animate-spin'} />
        </Card>
      ) : !webhooks.length ? (
        <Card className={'p-4'}>
          <p className={'text-sm text-muted-foreground'}>There are no webhooks.</p>
        </Card>
      ) : (
        webhooks.map((webhook) => (
          <WebhookRow
            key={webhook.id}
            webhook={webhook}
            types={types}
            owner={organization}
            updateWebhook={(updated) =>
              mutateWebhooks((current) => current?.map((w) => (w.id === updated.id ? updated : w)), false)
            }
            mutate={() => mutateWebhooks()}
          />
        ))
      )}
    </div>
  );
}
