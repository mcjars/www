import bytes from 'bytes';
import {
  CoffeeIcon,
  DownloadIcon,
  FileArchiveIcon,
  FileBoxIcon,
  FileCheckIcon,
  LucideIcon,
  PackageOpenIcon,
  PlayIcon,
  ServerIcon,
  TerminalIcon,
} from 'lucide-react';
import { ReactNode, useId } from 'react';
import { useLocalStorage } from 'usehooks-ts';
import { Artifact, Build, InstallStep } from '~/api/builds/index.ts';
import { Software } from '~/api/software.ts';
import CodeBlock from '~/components/code-block.tsx';
import { Badge } from '~/components/ui/badge.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '~/components/ui/select.tsx';
import { getPlatformLabel, getRuntimeLabel, getStartCommand } from '~/lib/artifacts.ts';
import { cn } from '~/lib/utils.ts';

const METHODS = [
  { value: 'files', label: 'Download files', icon: DownloadIcon },
  { value: 'script', label: 'Install script', icon: TerminalIcon },
  { value: 'mcvcli', label: 'mcvcli', icon: ServerIcon },
] as const;

const SHELLS = [
  { value: 'bash', label: 'Linux or macOS' },
  { value: 'powershell', label: 'Windows' },
] as const;

const MEMORY_OPTIONS = [2, 4, 6, 8, 12, 16];

type DownloadStep = Extract<InstallStep, { type: 'download' }>;

function isArchive(step: DownloadStep) {
  return step.file.endsWith('.zip');
}

function InlineCode({ children }: { children: ReactNode }) {
  return (
    <code className={'inline-block max-w-full rounded bg-muted px-1.5 py-0.5 text-xs text-foreground break-all'}>
      {children}
    </code>
  );
}

function OptionGroup<T extends string>({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: readonly { value: T; label: string; icon?: LucideIcon }[];
  value: T;
  onChange: (value: T) => void;
}) {
  const name = useId();

  return (
    <fieldset className={'min-w-0'}>
      <legend className={'mb-1.5 text-sm text-muted-foreground'}>{label}</legend>
      <div className={'inline-flex max-w-full flex-row flex-wrap gap-1 rounded-lg border bg-sidebar p-1'}>
        {options.map((option) => (
          <label
            key={option.value}
            className={cn(
              'flex cursor-pointer flex-row items-center gap-2 rounded-md px-2.5 py-1.5 text-sm font-medium sm:px-3 text-muted-foreground transition-colors hover:text-foreground',
              'has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50',
              option.value === value && 'bg-secondary text-foreground',
            )}
          >
            <input
              type={'radio'}
              name={name}
              className={'sr-only'}
              checked={option.value === value}
              onChange={() => onChange(option.value)}
            />
            {option.icon && <option.icon size={16} className={'max-sm:hidden'} aria-hidden />}
            {option.label}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

function Step({
  icon: Icon,
  title,
  description,
  action,
  children,
}: {
  icon: LucideIcon;
  title: string;
  description?: ReactNode;
  action?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <li className={'group relative flex flex-row gap-3 pb-6 last:pb-0 sm:gap-4'}>
      <span className={'absolute top-9 bottom-0 left-[18px] w-px bg-border group-last:hidden'} aria-hidden />
      <span className={'flex h-9 w-9 shrink-0 items-center justify-center rounded-full border bg-sidebar'} aria-hidden>
        <Icon size={16} />
      </span>
      <div className={'min-w-0 flex-1'}>
        <div className={'flex min-h-9 flex-row flex-wrap items-center justify-between gap-2'}>
          <h3 className={'font-semibold'}>{title}</h3>
          {action}
        </div>
        {description && <p className={'text-sm text-muted-foreground'}>{description}</p>}
        {children}
      </div>
    </li>
  );
}

function DownloadRow({ step, label }: { step: DownloadStep; label?: string }) {
  const archive = isArchive(step);
  const Icon = archive ? FileArchiveIcon : FileBoxIcon;
  const path = step.file.split('/');
  const name = path.pop();
  const folder = path.join('/');
  const renamed = !archive && new URL(step.url).pathname.split('/').pop() !== name;

  return (
    <li className={'flex flex-row flex-wrap items-center gap-3 rounded-md border bg-sidebar p-3'}>
      <Icon size={24} className={'shrink-0 text-muted-foreground'} aria-hidden />
      <div className={'min-w-40 flex-1'}>
        <p className={'flex flex-row flex-wrap items-center gap-2 font-medium'}>
          <span className={'break-all'}>{label ?? (archive ? 'Server files (.zip)' : name)}</span>
          {step.file.startsWith('cache/') && <Badge variant={'outline'}>Optional</Badge>}
        </p>
        <p className={'text-sm text-muted-foreground'}>
          {bytes(step.size)}
          {renamed && ', rename the file to this name after downloading'}
          {folder && (
            <>
              {', put it into a '}
              <InlineCode>{folder}</InlineCode> folder
            </>
          )}
        </p>
      </div>
      <Button size={'sm'} variant={step.file.startsWith('cache/') ? 'outline' : 'default'} asChild>
        <a href={step.url} aria-label={`Download ${step.file}`} download>
          <DownloadIcon size={16} />
          Download
        </a>
      </Button>
    </li>
  );
}

function RuntimeStep({ artifact }: { artifact: Artifact }) {
  const { runtime } = artifact;

  if (runtime.type === 'native') return null;
  if (runtime.type !== 'java') {
    const libraries = runtime.type === 'python' ? (runtime.required_libs ?? []) : [];

    return (
      <Step
        icon={CoffeeIcon}
        title={`Install ${getRuntimeLabel(artifact)}`}
        description={
          libraries.length > 0 && (
            <>
              Your system also needs these libraries: <InlineCode>{libraries.join(', ')}</InlineCode>
            </>
          )
        }
      />
    );
  }

  // Adoptium has no builds below Java 8
  const version = Math.max(runtime.version, 8);

  return (
    <Step
      icon={CoffeeIcon}
      title={`Install Java ${version}`}
      description={
        <>
          Already installed? <InlineCode>java -version</InlineCode> shows which version you have.
        </>
      }
      action={
        <Button size={'sm'} variant={'outline'} asChild>
          <a
            href={`https://adoptium.net/temurin/releases/?version=${version}`}
            target={'_blank'}
            rel={'noopener noreferrer'}
          >
            Get Java {version}
          </a>
        </Button>
      }
    />
  );
}

function EulaStep() {
  return (
    <Step
      icon={FileCheckIcon}
      title={'Accept the Minecraft EULA'}
      description={
        <>
          The server doesn't run without it. After the first start, open <InlineCode>eula.txt</InlineCode>, change it to{' '}
          <InlineCode>eula=true</InlineCode> and start the server again.
        </>
      }
    />
  );
}

function MemorySelect({ value, onChange }: { value: number; onChange: (value: number) => void }) {
  return (
    <Select value={String(value)} onValueChange={(value) => onChange(Number(value))}>
      <SelectTrigger className={'w-36'} aria-label={'Server memory'}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent position={'popper'}>
        {MEMORY_OPTIONS.map((option) => (
          <SelectItem key={option} value={String(option)}>
            {option} GB memory
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

export default function InstallGuide({ build, kind }: { build: Build; kind: Software['kind'] }) {
  const [platform, setPlatform] = useLocalStorage<string | null>('install-platform', null);
  const [selectedMethod, setMethod] = useLocalStorage<(typeof METHODS)[number]['value']>('install-method', 'files');
  const [memory, setMemory] = useLocalStorage('install-memory', 4);
  const [shell, setShell] = useLocalStorage<(typeof SHELLS)[number]['value']>(
    'install-shell',
    navigator.userAgent.includes('Windows') ? 'powershell' : 'bash',
  );

  const artifact =
    build.artifacts.find((artifact) => getPlatformLabel(artifact) === platform) ??
    build.artifacts.find(({ platform }) => platform?.os === 'windows' && navigator.userAgent.includes('Windows')) ??
    build.artifacts[0];
  if (!artifact) return <p className={'text-sm text-muted-foreground'}>This build has no files to install.</p>;

  const { runtime } = artifact;
  const steps = artifact.installation.flat();
  const downloads = steps.filter((step) => step.type === 'download');
  const archives = steps.filter((step) => step.type === 'unzip');
  const keep = archives.flatMap((step) => step.keep ?? []);
  const replacedFolders = steps.flatMap((step) =>
    step.type === 'remove' && !downloads.some(({ file }) => file === step.location) ? [step.location] : [],
  );
  const startCommand = getStartCommand(artifact, { memory, nogui: kind === 'server' });
  const hasMemory = runtime.type === 'java' && !artifact.launch;

  const methods = METHODS.filter(({ value }) => value !== 'mcvcli' || !kind.endsWith('_bedrock'));
  const method = methods.find(({ value }) => value === selectedMethod)?.value ?? 'files';
  const isWindows = artifact.platform ? artifact.platform.os === 'windows' : shell === 'powershell';
  const startScript = isWindows ? 'start.bat' : 'start.sh';

  return (
    <div className={'flex max-w-3xl flex-col gap-6'}>
      <OptionGroup label={'How do you want to install it?'} options={methods} value={method} onChange={setMethod} />
      {build.artifacts.length > 1 && (
        <OptionGroup
          label={'What does your server run on?'}
          options={build.artifacts.map((entry) => ({
            value: getPlatformLabel(entry) ?? '',
            label: getPlatformLabel(entry) ?? '',
          }))}
          value={getPlatformLabel(artifact) ?? ''}
          onChange={setPlatform}
        />
      )}

      {method === 'script' && !artifact.platform && (
        <OptionGroup label={'What does your server run on?'} options={SHELLS} value={shell} onChange={setShell} />
      )}

      {method === 'files' && (
        <ol>
          <Step
            icon={DownloadIcon}
            title={downloads.length > 1 ? `Download ${downloads.length} files` : 'Download the server'}
            description={`Put ${downloads.length > 1 ? 'them' : 'it'} into your server folder. For a new server, create an empty folder first.`}
          >
            <ul className={'mt-3 flex flex-col gap-2'}>
              {downloads.map((step) => (
                <DownloadRow
                  key={step.file}
                  step={step}
                  label={
                    archives.length > 1 && isArchive(step) ? new URL(step.url).pathname.split('/').pop() : undefined
                  }
                />
              ))}
            </ul>
          </Step>
          {archives.length > 0 && (
            <Step
              icon={PackageOpenIcon}
              title={`Unpack the ${archives.length > 1 ? 'zips' : 'zip'} into your server folder`}
              description={`You can delete ${archives.length > 1 ? 'them' : 'the zip'} afterwards.`}
            >
              {(replacedFolders.length > 0 || keep.length > 0) && (
                <div className={'mt-3 rounded-md border bg-sidebar p-3 text-sm'}>
                  <p className={'font-medium'}>Updating an existing server?</p>
                  {replacedFolders.map((folder) => (
                    <p key={folder} className={'mt-1 text-muted-foreground'}>
                      Delete the old <InlineCode>{folder}</InlineCode> folder before you unpack.
                    </p>
                  ))}
                  {keep.length > 0 && (
                    <>
                      <p className={'mt-1 text-muted-foreground'}>
                        Don't overwrite these files, they hold your settings:
                      </p>
                      <ul className={'mt-2 flex flex-row flex-wrap gap-1.5'}>
                        {keep.map((file) => (
                          <li key={file}>
                            <InlineCode>{file}</InlineCode>
                          </li>
                        ))}
                      </ul>
                    </>
                  )}
                </div>
              )}
            </Step>
          )}
          <RuntimeStep artifact={artifact} />
          {startCommand && (
            <Step
              icon={PlayIcon}
              title={'Start the server'}
              description={
                <>
                  Open {artifact.platform?.os === 'windows' ? 'PowerShell' : 'a terminal'} in your server folder and run
                  this command.
                  {'min_glibc' in runtime &&
                    runtime.min_glibc &&
                    ` Your system needs glibc ${runtime.min_glibc} or newer.`}
                </>
              }
              action={hasMemory && <MemorySelect value={memory} onChange={setMemory} />}
            >
              <CodeBlock wrap code={startCommand} />
            </Step>
          )}
          {artifact.eula_required && <EulaStep />}
        </ol>
      )}

      {method === 'script' && (
        <ol>
          <Step
            icon={TerminalIcon}
            title={'Run the install script'}
            description={
              isWindows ? (
                'Open PowerShell in your server folder and run this command.'
              ) : (
                <>
                  Open a terminal in your server folder and run this command. It needs <InlineCode>curl</InlineCode>
                  {archives.length > 0 && (
                    <>
                      {' '}
                      and <InlineCode>unzip</InlineCode>
                    </>
                  )}
                  .
                </>
              )
            }
            action={hasMemory && <MemorySelect value={memory} onChange={setMemory} />}
          >
            <CodeBlock
              wrap
              code={
                isWindows
                  ? `irm '${window.location.origin}/api/v4/builds/${build.uuid}/script/powershell?start=true${hasMemory ? `&memory=${memory * 1024}` : ''}' | iex`
                  : `bash <(curl -s ${window.location.origin}/install.sh) ${build.uuid}${hasMemory ? ` ${memory * 1024}` : ''}`
              }
            />
            {replacedFolders.length > 0 && (
              <p className={'mt-2 text-sm text-muted-foreground'}>
                Replaces the <InlineCode>{replacedFolders.join(', ')}</InlineCode> folder if there is one.
              </p>
            )}
            {keep.length > 0 && (
              <p className={'mt-2 text-sm text-muted-foreground'}>Keeps your settings when you update a server.</p>
            )}
          </Step>
          <RuntimeStep artifact={artifact} />
          <Step
            icon={PlayIcon}
            title={'Start the server'}
            description={
              <>
                The script creates <InlineCode>{startScript}</InlineCode>. If you already have one, it stays as it is.
              </>
            }
          >
            <CodeBlock wrap code={isWindows ? `.\\${startScript}` : `./${startScript}`} />
          </Step>
          {artifact.eula_required && <EulaStep />}
        </ol>
      )}

      {method === 'mcvcli' && (
        <ol>
          <Step
            icon={DownloadIcon}
            title={'Install mcvcli'}
            description={'A command-line tool that installs, updates and runs servers on Linux, macOS and Windows.'}
            action={
              <Button size={'sm'} variant={'outline'} asChild>
                <a href={'https://github.com/mcjars/mcvcli#installation'} target={'_blank'} rel={'noopener noreferrer'}>
                  Get mcvcli
                </a>
              </Button>
            }
          />
          <Step
            icon={ServerIcon}
            title={'Create the server'}
            description={'Run this in an empty folder.'}
            action={<MemorySelect value={memory} onChange={setMemory} />}
          >
            <CodeBlock
              wrap
              code={[
                'mcvcli init . --file=install',
                `--type=${build.software.toUpperCase()}`,
                `--version="${build.version_id ?? build.project_version_id}"`,
                `--build="${build.name}"`,
                `--ram=${memory * 1024}`,
              ].join(' ')}
            />
            <p className={'mt-3 text-sm text-muted-foreground'}>
              Already have a server made with mcvcli? Switch it to this build instead:
            </p>
            <CodeBlock wrap code={`mcvcli install --file=install --build=${build.uuid}`} />
          </Step>
          <Step
            icon={PlayIcon}
            title={'Start the server'}
            description={`Installs ${getRuntimeLabel(artifact)} if it's missing and asks you to accept the Minecraft EULA.`}
          >
            <CodeBlock wrap code={'mcvcli start'} />
          </Step>
        </ol>
      )}
    </div>
  );
}
