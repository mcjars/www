import { useInfiniteQuery, useQuery, useQueryClient } from '@tanstack/react-query';
import { ArrowLeftIcon } from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Link, useLocation, useParams, useSearchParams } from 'react-router';
import { useDebounceValue } from 'usehooks-ts';
import apiGetBuild from '~/api/builds/build.ts';
import apiGetBuildConfigs from '~/api/builds/configs.ts';
import apiGetBuilds, { Build } from '~/api/builds/index.ts';
import apiGetSoftware from '~/api/software.ts';
import apiGetVersion from '~/api/version.ts';
import ConfigViewer from '~/components/config-viewer.tsx';
import InstallGuide from '~/components/install-guide.tsx';
import SoftwareIcon from '~/components/software-icon.tsx';
import { Alert, AlertDescription } from '~/components/ui/alert.tsx';
import { Badge } from '~/components/ui/badge.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Input } from '~/components/ui/input.tsx';
import { Skeleton } from '~/components/ui/skeleton.tsx';
import { useIsMobile } from '~/hooks/use-mobile.tsx';
import { getDownloadSize, getRuntimeLabel } from '~/lib/artifacts.ts';
import { cn, isSameTypeId } from '~/lib/utils.ts';

const VIEWS = ['install', 'configs', 'changes'] as const;

const BUILDS_PER_PAGE = 50;

function ChannelBadge({ channel }: Pick<Build, 'channel'>) {
  return (
    <Badge variant={['stable', 'recommended'].includes(channel) ? 'outline' : 'destructive'}>
      {channel[0].toUpperCase() + channel.slice(1)}
    </Badge>
  );
}

export default function PageTypeVersion() {
  const { type = '', version: versionParam = '' } = useParams<{ type: string; version: string }>();
  const location = useLocation();
  const queryClient = useQueryClient();
  const mobile = useIsMobile(1280);

  const [searchParams, setSearchParams] = useSearchParams();
  const setParam = useCallback(
    (name: string, value?: string | null) =>
      setSearchParams(
        (prev) => {
          const params = new URLSearchParams(prev);
          if (value) params.set(name, value);
          else params.delete(name);
          return params;
        },
        { replace: true, preventScrollReset: true, state: location.state },
      ),
    [setSearchParams, location.state],
  );

  const buildParam = searchParams.get('build') ?? undefined;
  const search = searchParams.get('search') ?? '';
  const view = VIEWS.find((view) => view === searchParams.get('view')) ?? 'install';
  const [debouncedSearch] = useDebounceValue(search, 300);
  const [mobilePane, setMobilePane] = useState<'builds' | 'build'>(buildParam ? 'build' : 'builds');
  const [configLocation, setConfigLocation] = useState<string | null>(null);
  const buildsScrollRef = useRef<HTMLDivElement>(null);
  const buildsSentinelRef = useRef<HTMLDivElement>(null);

  const { data: software } = useQuery({ queryKey: ['software'], queryFn: () => apiGetSoftware() });
  const typeData = useMemo(() => software?.find((entry) => isSameTypeId(entry.id, type)), [software, type]);

  const { data: version, isError: isVersionError } = useQuery({
    queryKey: ['version', type, versionParam],
    queryFn: () => apiGetVersion(type, versionParam),
  });

  const {
    data: buildsResponse,
    fetchNextPage,
    hasNextPage,
    isFetchingNextPage,
  } = useInfiniteQuery({
    queryKey: ['builds', type, version?.id, debouncedSearch],
    queryFn: ({ pageParam }) =>
      apiGetBuilds(type, version?.id as string, {
        page: pageParam,
        perPage: BUILDS_PER_PAGE,
        search: debouncedSearch,
      }),
    initialPageParam: 1,
    getNextPageParam: (lastPage) =>
      lastPage.page * lastPage.per_page < lastPage.total ? lastPage.page + 1 : undefined,
    enabled: Boolean(version),
  });
  const builds = useMemo(() => buildsResponse?.pages.flatMap((page) => page.data), [buildsResponse]);

  const selectedUuid = buildParam ?? version?.latest.uuid;
  const listedBuild = useMemo(
    () => [...(version ? [version.latest] : []), ...(builds ?? [])].find((build) => build.uuid === selectedUuid),
    [version, builds, selectedUuid],
  );

  useEffect(() => {
    if (listedBuild) queryClient.setQueryData(['build', listedBuild.uuid], listedBuild);
  }, [listedBuild, queryClient]);

  const { data: requestedBuild, isError: isRequestedBuildError } = useQuery({
    queryKey: ['build', selectedUuid],
    queryFn: () => apiGetBuild(selectedUuid as string),
    enabled: Boolean(builds && !listedBuild),
  });

  const build = listedBuild ?? requestedBuild;
  const isForeignBuild = Boolean(
    build &&
      version &&
      !(
        isSameTypeId(build.software, type) &&
        [build.version_id, build.project_version_id, build.bedrock_version_id].includes(version.id)
      ),
  );

  const { data: configs, isError: isConfigsError } = useQuery({
    queryKey: ['build-configs', build?.uuid],
    queryFn: () => apiGetBuildConfigs(build?.uuid as string),
    enabled: Boolean(build && !isForeignBuild),
  });

  useEffect(() => {
    const root = buildsScrollRef.current;
    const sentinel = buildsSentinelRef.current;
    if (!root || !sentinel) return;

    const observer = new IntersectionObserver(
      (entries) => {
        if (entries[0]?.isIntersecting && hasNextPage && !isFetchingNextPage) {
          fetchNextPage();
        }
      },
      { root, rootMargin: '200px' },
    );

    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [builds, hasNextPage, isFetchingNextPage, fetchNextPage]);

  const viewLabels = {
    install: 'Install',
    configs: configs ? `Configs (${configs.length})` : 'Configs',
    changes: build ? `Changes (${build.changes.length})` : 'Changes',
  };
  const versionRuntime = version?.latest.artifacts[0] && getRuntimeLabel(version.latest.artifacts[0]);
  const buildTotal = buildsResponse?.pages[0]?.total ?? version?.builds;

  return (
    <div className={'flex h-full min-h-0 flex-col overflow-hidden pb-2'}>
      <div className={'mb-2 flex shrink-0 flex-row items-center gap-3'}>
        <Button variant={'outline'} size={'icon'} aria-label={'Back to versions'} asChild>
          <Link to={`/${type}/versions${location.state?.versionsSearch ?? ''}`}>
            <ArrowLeftIcon size={16} />
          </Link>
        </Button>
        <SoftwareIcon icon={typeData?.icon} name={typeData?.name} className={'h-10 w-10 shrink-0 rounded-md'} />
        <div className={'min-w-0'}>
          <h1 className={'flex flex-row items-center gap-2 text-2xl font-semibold'}>
            <span className={'truncate'}>
              {typeData?.name ?? type} {version?.id ?? versionParam}
            </span>
            {version && (
              <Badge variant={version.type === 'release' ? 'outline' : 'destructive'}>
                {version.type.toUpperCase()}
              </Badge>
            )}
          </h1>
          {version && (
            <p className={'truncate text-sm text-muted-foreground'}>
              {[
                `${version.builds} Build${version.builds === 1 ? '' : 's'}`,
                versionRuntime,
                new Date(version.created).toLocaleDateString(),
              ]
                .filter(Boolean)
                .join(', ')}
            </p>
          )}
        </div>
      </div>

      {(typeData?.experimental || typeData?.deprecated) && (
        <Alert className={'mb-2 shrink-0'} variant={'destructive'}>
          <AlertDescription>
            <p>
              Keep in mind, <span className={'font-semibold'}>{typeData.name}</span> is{' '}
              {typeData.experimental ? 'experimental' : 'deprecated'} and may not work as expected. Take backups!
            </p>
          </AlertDescription>
        </Alert>
      )}

      {isVersionError ? (
        <Card className={'p-6 text-sm text-muted-foreground'}>This version could not be found.</Card>
      ) : (
        <>
          {mobile && (
            <div className={'mb-2 grid shrink-0 grid-cols-2 gap-2'}>
              <Button variant={mobilePane === 'builds' ? 'default' : 'outline'} onClick={() => setMobilePane('builds')}>
                Builds
              </Button>
              <Button variant={mobilePane === 'build' ? 'default' : 'outline'} onClick={() => setMobilePane('build')}>
                <span className={'truncate'}>{build?.name ?? 'Build'}</span>
              </Button>
            </div>
          )}

          <div className={'flex min-h-0 flex-1 flex-row gap-2'}>
            <Card
              className={cn(
                'min-h-0 flex-col overflow-hidden',
                mobile ? 'w-full' : 'w-80 shrink-0',
                mobile && mobilePane !== 'builds' ? 'hidden' : 'flex',
              )}
            >
              <div className={'border-b p-2'}>
                <Input
                  placeholder={'Search Build'}
                  value={search}
                  onChange={(e) => setParam('search', e.target.value)}
                />
                {buildTotal !== undefined && (
                  <p className={'mt-2 px-1 text-xs text-muted-foreground'}>
                    {buildTotal.toLocaleString()} build{buildTotal === 1 ? '' : 's'}
                  </p>
                )}
              </div>

              <div ref={buildsScrollRef} className={'min-h-0 flex-1 overflow-y-auto p-2'}>
                {!builds ? (
                  <>
                    <Skeleton className={'mb-1 h-14 rounded-lg'} />
                    <Skeleton className={'mb-1 h-14 rounded-lg'} />
                    <Skeleton className={'mb-1 h-14 rounded-lg'} />
                  </>
                ) : (
                  <>
                    {builds.map((entry) => (
                      <button
                        key={entry.uuid}
                        type={'button'}
                        aria-current={entry.uuid === selectedUuid}
                        onClick={() => {
                          setParam('build', entry.uuid);
                          setMobilePane('build');
                        }}
                        className={cn(
                          'mb-1 w-full cursor-pointer rounded-lg px-3 py-2 text-left transition-colors',
                          entry.uuid === selectedUuid ? 'bg-accent text-accent-foreground' : 'hover:bg-accent/50',
                        )}
                      >
                        <span className={'flex flex-row items-center justify-between gap-2'}>
                          <span className={'truncate font-medium'}>{entry.name}</span>
                          <ChannelBadge channel={entry.channel} />
                        </span>
                        <span className={'block truncate text-xs text-muted-foreground'}>
                          {[
                            entry.created && new Date(entry.created).toLocaleDateString(),
                            entry.artifacts.map(getDownloadSize).join(' / '),
                          ]
                            .filter(Boolean)
                            .join(', ')}
                        </span>
                      </button>
                    ))}
                    {!builds.length && (
                      <p className={'py-2 text-center text-sm text-muted-foreground'}>No builds found.</p>
                    )}
                    {isFetchingNextPage && <Skeleton className={'mb-1 h-14 rounded-lg'} />}
                  </>
                )}
                <div ref={buildsSentinelRef} className={'h-px w-full'} />
              </div>
            </Card>

            <Card
              className={cn(
                'min-h-0 min-w-0 flex-1 flex-col overflow-hidden',
                mobile && mobilePane !== 'build' ? 'hidden' : 'flex',
              )}
            >
              {isRequestedBuildError || isForeignBuild ? (
                <p className={'p-6 text-sm text-muted-foreground'}>This build could not be found for this version.</p>
              ) : !build || !typeData ? (
                <div className={'p-4'}>
                  <Skeleton className={'mb-2 h-10 rounded-lg'} />
                  <Skeleton className={'h-40 rounded-lg'} />
                </div>
              ) : (
                <>
                  <div className={'flex shrink-0 flex-row flex-wrap items-center justify-between gap-2 border-b p-3'}>
                    <div className={'min-w-0'}>
                      <h2 className={'flex flex-row items-center gap-2 text-xl font-semibold'}>
                        <span className={'truncate'}>{build.name}</span>
                        <ChannelBadge channel={build.channel} />
                      </h2>
                      {build.created && (
                        <p className={'text-sm text-muted-foreground'}>{new Date(build.created).toLocaleString()}</p>
                      )}
                    </div>
                    <div className={'flex flex-row flex-wrap gap-2'}>
                      {VIEWS.map((entry) => (
                        <Button
                          key={entry}
                          size={'sm'}
                          variant={view === entry ? 'default' : 'outline'}
                          aria-pressed={view === entry}
                          onClick={() => setParam('view', entry === 'install' ? null : entry)}
                        >
                          {viewLabels[entry]}
                        </Button>
                      ))}
                    </div>
                  </div>

                  <div
                    className={cn(
                      'min-h-0 flex-1 p-3',
                      view === 'configs' ? 'flex flex-col overflow-hidden' : 'overflow-y-auto',
                    )}
                  >
                    {view === 'install' && <InstallGuide build={build} kind={typeData.kind} />}

                    {view === 'configs' &&
                      (isConfigsError ? (
                        <p className={'text-sm text-muted-foreground'}>The configs could not be loaded.</p>
                      ) : !configs ? (
                        <Skeleton className={'h-40 rounded-lg'} />
                      ) : !configs.length ? (
                        <p className={'text-sm text-muted-foreground'}>This build has no configs.</p>
                      ) : (
                        <ConfigViewer
                          compact
                          configs={configs}
                          location={configLocation}
                          onLocationChange={setConfigLocation}
                        />
                      ))}

                    {view === 'changes' &&
                      (build.changes.length ? (
                        <ul className={'flex list-disc flex-col gap-1 pl-5 text-sm'}>
                          {build.changes.map((change, i) => (
                            <li key={i} className={'whitespace-pre-wrap break-words'}>
                              {change}
                            </li>
                          ))}
                        </ul>
                      ) : (
                        <p className={'text-sm text-muted-foreground'}>This build has no listed changes.</p>
                      ))}
                  </div>
                </>
              )}
            </Card>
          </div>
        </>
      )}
    </div>
  );
}
