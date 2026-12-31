import { CheckIcon, CopyIcon } from 'lucide-react';
import { Fragment, useState } from 'react';
import { Button } from '~/components/ui/button.tsx';
import { useToast } from '~/hooks/use-toast.ts';
import { cn } from '~/lib/utils.ts';

export default function CodeBlock({ code, wrap = false }: { code: string; wrap?: boolean }) {
  const { toast } = useToast();
  const [copied, setCopied] = useState(false);

  return (
    <div className={'relative mt-2'}>
      <pre
        className={cn('border rounded-md bg-sidebar p-3 pr-12 text-xs overflow-x-auto', wrap && 'whitespace-pre-wrap')}
      >
        <code>
          {wrap
            ? code.split(' ').map((part, i) => (
                <Fragment key={i}>
                  {i > 0 && ' '}
                  <span className={'inline-block max-w-full break-all'}>{part}</span>
                </Fragment>
              ))
            : code}
        </code>
      </pre>
      <Button
        size={'icon'}
        variant={'ghost'}
        className={'absolute top-1 right-1 h-8 w-8'}
        aria-label={'Copy to clipboard'}
        onClick={() => {
          navigator.clipboard.writeText(code).then(() => {
            setCopied(true);
            setTimeout(() => setCopied(false), 1500);
            toast({ title: 'Copied', description: 'Copied to your clipboard.' });
          });
        }}
      >
        {copied ? <CheckIcon size={16} /> : <CopyIcon size={16} />}
      </Button>
    </div>
  );
}
