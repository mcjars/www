import clsx from 'clsx';
import { GaugeIcon } from 'lucide-react';
import { Card } from '~/components/ui/card.tsx';
import { Skeleton } from '~/components/ui/skeleton.tsx';

type StatCardProps = {
  icon: typeof GaugeIcon;
  label: string;
  value: string | number | undefined;
  hint?: string;
  change?: number | null;
  invertChange?: boolean;
};

export default function StatCard({ icon: Icon, label, value, hint, change, invertChange }: StatCardProps) {
  const positive = change !== undefined && change !== null && (invertChange ? change < 0 : change > 0);

  return (
    <Card className={'p-4 flex flex-row items-center justify-between'}>
      <Icon className={'w-8 h-8 text-muted-foreground shrink-0'} />

      <div className={'flex flex-col text-right items-end min-w-0'}>
        <h1 className={'text-xl font-semibold truncate'}>
          {value === undefined ? (
            <Skeleton className={'w-20 h-7'} />
          ) : typeof value === 'number' ? (
            value.toLocaleString()
          ) : (
            value
          )}
        </h1>
        <p className={'text-sm text-muted-foreground truncate'}>{label}</p>
        {change !== undefined && (
          <p
            className={clsx(
              'text-xs truncate',
              change === null || change === 0
                ? 'text-muted-foreground/70'
                : positive
                  ? 'text-green-500'
                  : 'text-red-400',
            )}
          >
            {change === null ? 'none in previous period' : `${change > 0 ? '+' : ''}${change.toFixed(1)}% vs previous`}
          </p>
        )}
        {hint && <p className={'text-xs text-muted-foreground/70 truncate'}>{hint}</p>}
      </div>
    </Card>
  );
}
