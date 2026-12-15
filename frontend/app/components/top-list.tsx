import { Card } from '~/components/ui/card.tsx';

type TopListProps = {
  title: string;
  entries: { label: string; value: string; sub?: string; share?: number }[];
  emptyText?: string;
};

export default function TopList({ title, entries, emptyText = 'No data in this window.' }: TopListProps) {
  return (
    <Card className={'p-4'}>
      <h2 className={'text-lg font-semibold mb-2'}>{title}</h2>

      {!entries.length ? (
        <p className={'text-sm text-muted-foreground'}>{emptyText}</p>
      ) : (
        <div className={'flex flex-col'}>
          {entries.map((entry) => (
            <div key={entry.label} className={'relative py-1.5 border-b border-border last:border-0'}>
              {entry.share !== undefined && (
                <div
                  className={'absolute inset-y-0.5 left-0 rounded-sm bg-primary/10'}
                  style={{ width: `${Math.min(entry.share * 100, 100)}%` }}
                />
              )}

              <div className={'relative flex flex-row items-center justify-between gap-2 px-1'}>
                <span className={'text-sm truncate font-mono'} title={entry.label}>
                  {entry.label || '(none)'}
                </span>
                <span className={'text-sm shrink-0 text-right'}>
                  {entry.value}
                  {entry.sub && <span className={'text-xs text-muted-foreground ml-2'}>{entry.sub}</span>}
                </span>
              </div>
            </div>
          ))}
        </div>
      )}
    </Card>
  );
}
