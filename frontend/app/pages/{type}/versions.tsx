import bytes from 'bytes';
import {
  ChevronDown,
  DownloadIcon,
  ExternalLinkIcon,
  ListIcon,
  RefreshCwIcon,
  SearchIcon,
  TriangleAlertIcon,
} from 'lucide-react';
import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate, useParams, useSearchParams } from 'react-router';
import { useLocalStorage } from 'usehooks-ts';
import apiGetBuilds, { Artifact } from '~/api/builds/index.ts';
import apiGetSoftware from '~/api/software.ts';
import apiGetVersions, { Version } from '~/api/versions.ts';
import SoftwareIcon from '~/components/software-icon.tsx';
import { Alert, AlertDescription } from '~/components/ui/alert.tsx';
import { Badge } from '~/components/ui/badge.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '~/components/ui/collapsible.tsx';
import { Drawer, DrawerContent, DrawerHeader, DrawerTitle } from '~/components/ui/drawer.tsx';
import { Input } from '~/components/ui/input.tsx';
import {
  Pagination,
  PaginationContent,
  PaginationEllipsis,
  PaginationItem,
  PaginationLink,
  PaginationNext,
  PaginationPrevious,
} from '~/components/ui/pagination.tsx';
import { Popover, PopoverContent, PopoverTrigger } from '~/components/ui/popover.tsx';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '~/components/ui/select.tsx';
import { Skeleton } from '~/components/ui/skeleton.tsx';
import { ResponsiveTooltip, Tooltip, TooltipContent, TooltipTrigger } from '~/components/ui/tooltip.tsx';
import { useIsMobile } from '~/hooks/use-mobile.tsx';
import { isSameTypeId } from '~/lib/utils.ts';

const VERSION_TYPES: Record<string, Version['type']> = {
  stable: 'release',
  snapshot: 'snapshot',
  beta: 'beta',
  alpha: 'alpha',
};

const RUNTIME_NAMES = { java: 'Java', python: 'Python', php: 'PHP' };

const getRuntimeLabel = ({ runtime }: Artifact) =>
  runtime.type === 'native' ? null : `${RUNTIME_NAMES[runtime.type]} ${runtime.version}`;

const OS_NAMES = { linux: 'Linux', windows: 'Windows', macos: 'macOS', android: 'Android' };

const getPlatformLabel = ({ platform }: Artifact) =>
  platform && [OS_NAMES[platform.os], platform.arch, platform.libc].filter(Boolean).join(' ');

const getDownloadSize = ({ installation }: Artifact) =>
  bytes(
    installation
      .flat()
      .filter((step) => step.type === 'download')
      .reduce((a, c) => a + c.size, 0),
  );

export default function PageTypeVersions() {
  const { type = '' } = useParams<{ type: string }>();
  const navigate = useNavigate();

  const mobile = useIsMobile(1280);

  const [searchParams, setSearchParams] = useSearchParams();
  const setSearchParamsRef = useRef(setSearchParams);
  setSearchParamsRef.current = setSearchParams;
  const setParams = useCallback((entries: Record<string, string | number | null | undefined>) => {
    setSearchParamsRef.current(
      (prev) => {
        const params = new URLSearchParams(prev);
        for (const [name, value] of Object.entries(entries)) {
          if (value === null || value === undefined || value === '') params.delete(name);
          else params.set(name, String(value));
        }
        return params;
      },
      { replace: true, preventScrollReset: true },
    );
  }, []);
  const setParam = useCallback(
    (name: string, value: string | number | null | undefined) => setParams({ [name]: value }),
    [setParams],
  );
  const getNumberParam = (name: string) => {
    const raw = searchParams.get(name);
    return raw === null || raw === '' || Number.isNaN(Number(raw)) ? undefined : Number(raw);
  };

  const versionType = searchParams.get('type') ?? undefined;
  const search = searchParams.get('search') ?? undefined;
  const setSearch = (value?: string | null) => setParam('search', value);
  const browse = searchParams.get('browse') ?? undefined;
  const setBrowse = (value?: string | null) => setParam('browse', value);
  const versionPage = getNumberParam('page');
  const setVersionPage = (value?: number | null) => setParam('page', value);
  const buildSearch = searchParams.get('buildSearch') ?? undefined;
  const setBuildSearch = (value?: string | null) => setParam('buildSearch', value);
  const displayMode = searchParams.get('display') ?? undefined;
  const setDisplayMode = (value?: string | null) => setParam('display', value);
  const [installScript, setInstallScript] = useLocalStorage<'bash' | 'mcvcli'>('install-script', 'bash');
  const [versionsPerPage, setVersionsPerPage] = useLocalStorage<number>('versions-per-page', 24);
  const [hasCustomVersionsPerPage, setHasCustomVersionsPerPage] = useLocalStorage<boolean>(
    'versions-per-page-customized',
    false,
  );
  const [buildsPerPage, setBuildsPerPage] = useLocalStorage<number>('builds-per-page', 20);
  const [compactColumns, setCompactColumns] = useState(1);
  const versionsContainerRef = useRef<HTMLDivElement>(null);
  const buildsScrollRef = useRef<HTMLDivElement>(null);
  const buildsSentinelRef = useRef<HTMLDivElement>(null);

  const currentVersionPage = Math.max(versionPage ?? 1, 1);
  const effectiveDisplayMode = displayMode ?? (mobile ? 'list' : 'compact');

  const { data: software } = useQuery({ queryKey: ['software'], queryFn: () => apiGetSoftware() });

  const { data: versionsResponse } = useQuery({
    queryKey: ['versions', type, currentVersionPage, search ?? '', versionType ?? 'all', versionsPerPage],
    queryFn: () =>
      apiGetVersions(type, {
        page: currentVersionPage,
        perPage: versionsPerPage,
        search: search ?? '',
        type: versionType ? VERSION_TYPES[versionType] : undefined,
      }),
  });

  const {
    data: buildsResponse,
    fetchNextPage: fetchNextBuildPage,
    hasNextPage: hasNextBuildPage,
    isFetchingNextPage: isFetchingNextBuildPage,
  } = useInfiniteQuery({
    queryKey: ['builds', type, browse, buildSearch ?? '', buildsPerPage],
    queryFn: ({ pageParam }) =>
      apiGetBuilds(type, browse as string, {
        page: pageParam,
        perPage: buildsPerPage,
        search: buildSearch ?? '',
      }),
    initialPageParam: 1,
    getNextPageParam: (lastPage) =>
      lastPage.page * lastPage.per_page < lastPage.total ? lastPage.page + 1 : undefined,
    enabled: Boolean(browse),
  });

  const versions = versionsResponse?.data;
  const builds = useMemo(() => buildsResponse?.pages.flatMap((page) => page.data), [buildsResponse]);
  const buildTotal = buildsResponse?.pages[0]?.total ?? null;

  const expectedBuildCount = useMemo(
    () => (!browse ? 0 : (buildTotal ?? versions?.find((version) => version.id === browse)?.builds ?? 0)),
    [buildTotal, versions, browse],
  );

  useEffect(() => {
    setParam('buildSearch', '');
  }, [browse, setParam]);

  useEffect(() => {
    if (!browse) return;
    const root = buildsScrollRef.current;
    const sentinel = buildsSentinelRef.current;
    if (!root || !sentinel) return;

    const observer = new IntersectionObserver(
      (entries) => {
        if (entries[0]?.isIntersecting && hasNextBuildPage && !isFetchingNextBuildPage) {
          fetchNextBuildPage();
        }
      },
      { root, rootMargin: '200px' },
    );

    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [browse, builds, hasNextBuildPage, isFetchingNextBuildPage, fetchNextBuildPage]);

  useEffect(() => {
    const updateColumns = () => {
      if (effectiveDisplayMode !== 'compact' || mobile) {
        setCompactColumns(1);
        return;
      }

      const width = versionsContainerRef.current?.clientWidth ?? window.innerWidth;
      const minCardWidth = 480;
      setCompactColumns(Math.max(1, Math.floor(width / minCardWidth)));
    };

    updateColumns();
    window.addEventListener('resize', updateColumns);
    return () => window.removeEventListener('resize', updateColumns);
  }, [effectiveDisplayMode, mobile]);

  const recommendedVersionsPerPage = useMemo(() => {
    if (effectiveDisplayMode === 'list') return 24;

    const columns = effectiveDisplayMode === 'grid' ? (mobile ? 1 : 2) : Math.max(1, compactColumns);

    const rows = Math.max(4, Math.floor(24 / columns));
    return Math.min(200, Math.max(columns, rows * columns));
  }, [effectiveDisplayMode, mobile, compactColumns]);

  const versionPageSizeOptions = useMemo(
    () =>
      Array.from(new Set([12, 16, 20, 24, 32, 40, 50, 100, 200, recommendedVersionsPerPage, versionsPerPage])).sort(
        (a, b) => a - b,
      ),
    [recommendedVersionsPerPage, versionsPerPage],
  );

  useEffect(() => {
    if (!hasCustomVersionsPerPage && versionsPerPage !== recommendedVersionsPerPage) {
      setVersionsPerPage(recommendedVersionsPerPage);
    }
  }, [hasCustomVersionsPerPage, recommendedVersionsPerPage, versionsPerPage, setVersionsPerPage]);

  useEffect(() => {
    setParam('page', 1);
  }, [versionsPerPage, setParam]);

  const typeData = useMemo(() => software?.find((entry) => isSameTypeId(entry.id, type)), [software, type]);

  const totalVersionPages = versionsResponse
    ? Math.max(1, Math.ceil(versionsResponse.total / versionsResponse.per_page))
    : 1;

  const getVersionPageNumbers = useMemo(() => {
    const pages: (number | string)[] = [];
    const maxVisible = 5;
    const total = totalVersionPages;

    if (total <= maxVisible) {
      for (let i = 1; i <= total; i++) pages.push(i);
    } else {
      pages.push(1);
      if (currentVersionPage > 3) pages.push('...');
      for (let i = Math.max(2, currentVersionPage - 1); i <= Math.min(total - 1, currentVersionPage + 1); i++) {
        if (!pages.includes(i)) pages.push(i);
      }
      if (currentVersionPage < total - 2) pages.push('...');
      pages.push(total);
    }
    return pages;
  }, [totalVersionPages, currentVersionPage]);

  useEffect(() => {
    const isTypingTarget = (target: EventTarget | null) => {
      if (!(target instanceof HTMLElement)) return false;
      const tag = target.tagName;
      return target.isContentEditable || tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
    };

    const isPrevKey = (event: KeyboardEvent) => event.key === '<' || event.key === 'ArrowLeft';
    const isNextKey = (event: KeyboardEvent) => event.key === '>' || event.key === 'ArrowRight';

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      if (!isPrevKey(event) && !isNextKey(event)) return;
      if (isTypingTarget(event.target)) return;
      if (browse) return;

      event.preventDefault();
      if (isPrevKey(event)) {
        setParam('page', event.shiftKey ? 1 : Math.max(1, currentVersionPage - 1));
        return;
      }

      setParam('page', event.shiftKey ? totalVersionPages : currentVersionPage + 1);
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [browse, currentVersionPage, totalVersionPages, setParam]);

  const versionCount = versionsResponse?.total ?? null;

  const renderVersionPagination = (position: 'top' | 'bottom') => {
    const hasMultiplePages = totalVersionPages > 1;

    if (position === 'top' && !hasMultiplePages) return null;

    return (
      <div className={'flex flex-row flex-wrap items-center justify-end gap-2'}>
        {versionCount !== null && (
          <span className={'mr-auto text-sm text-muted-foreground'}>
            {versionCount.toLocaleString()} version{versionCount === 1 ? '' : 's'}
          </span>
        )}

        <Select
          value={hasCustomVersionsPerPage ? String(versionsPerPage) : 'auto'}
          onValueChange={(value) => {
            if (value === 'auto') {
              setHasCustomVersionsPerPage(false);
              setVersionsPerPage(recommendedVersionsPerPage);
              return;
            }

            setHasCustomVersionsPerPage(true);
            setVersionsPerPage(Number(value));
          }}
        >
          <SelectTrigger className={'w-44'}>
            <SelectValue placeholder={'Page Size'} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={'auto'}>Auto ({recommendedVersionsPerPage} / page)</SelectItem>
            {versionPageSizeOptions.map((size) => (
              <SelectItem key={size} value={String(size)}>
                {size} / page
              </SelectItem>
            ))}
          </SelectContent>
        </Select>

        {hasMultiplePages && (
          <Pagination className={'mx-0 w-fit justify-end'}>
            <PaginationContent>
              <PaginationItem>
                <PaginationPrevious
                  href='#'
                  onClick={(e) => {
                    e.preventDefault();
                    if (currentVersionPage > 1) setVersionPage(currentVersionPage - 1);
                  }}
                  className={currentVersionPage <= 1 ? 'pointer-events-none opacity-50' : 'cursor-pointer'}
                />
              </PaginationItem>

              {getVersionPageNumbers.map((pageNum, i) =>
                typeof pageNum === 'string' ? (
                  <PaginationItem key={`ellipsis-${i}`}>
                    <PaginationEllipsis />
                  </PaginationItem>
                ) : (
                  <PaginationItem key={pageNum}>
                    <PaginationLink
                      href='#'
                      isActive={pageNum === currentVersionPage}
                      onClick={(e) => {
                        e.preventDefault();
                        setVersionPage(pageNum as number);
                      }}
                    >
                      {pageNum}
                    </PaginationLink>
                  </PaginationItem>
                ),
              )}

              <PaginationItem>
                <PaginationNext
                  href='#'
                  onClick={(e) => {
                    e.preventDefault();
                    if (currentVersionPage < totalVersionPages) setVersionPage(currentVersionPage + 1);
                  }}
                  className={
                    currentVersionPage >= totalVersionPages ? 'pointer-events-none opacity-50' : 'cursor-pointer'
                  }
                />
              </PaginationItem>
            </PaginationContent>
          </Pagination>
        )}
      </div>
    );
  };

  const renderBuildsHeader = () => (
    <div className={'flex flex-row flex-wrap items-center justify-end gap-2'}>
      {buildTotal !== null && (
        <span className={'mr-auto text-sm text-muted-foreground'}>
          {buildTotal.toLocaleString()} build{buildTotal === 1 ? '' : 's'}
        </span>
      )}

      <Select value={String(buildsPerPage)} onValueChange={(value) => setBuildsPerPage(Number(value))}>
        <SelectTrigger className={'w-36'}>
          <SelectValue placeholder={'Page Size'} />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={'10'}>10 / page</SelectItem>
          <SelectItem value={'20'}>20 / page</SelectItem>
          <SelectItem value={'50'}>50 / page</SelectItem>
          <SelectItem value={'100'}>100 / page</SelectItem>
          <SelectItem value={'200'}>200 / page</SelectItem>
        </SelectContent>
      </Select>
    </div>
  );

  return (
    <>
      <Alert className={'mb-2'} variant={typeData?.deprecated || typeData?.experimental ? 'destructive' : 'default'}>
        <AlertDescription className={'flex flex-row items-center justify-between text-inherit'}>
          <div className={'flex flex-row items-center'}>
            <SoftwareIcon icon={typeData?.icon} className={'h-10 w-10 rounded-md mr-3'} />
            <div className={'flex flex-col justify-center'}>
              <h1 className={'text-2xl font-semibold flex flex-row items-center'}>{typeData?.name}</h1>
              <span className={'md:block hidden mt-1'}>
                <Badge
                  className={'mr-2'}
                  variant={typeData?.experimental || typeData?.deprecated ? 'destructive' : 'outline'}
                >
                  {typeData?.experimental ? 'Experimental' : typeData?.deprecated ? 'Deprecated' : 'Stable'}
                </Badge>

                {typeData?.description}
              </span>
            </div>
          </div>

          <a href={typeData?.homepage} target={'_blank'} rel={'noreferrer'}>
            <Button variant={'outline'}>
              <ExternalLinkIcon size={16} />
              Learn More
            </Button>
          </a>
        </AlertDescription>
      </Alert>

      {(typeData?.experimental || typeData?.deprecated) && (
        <Alert className={'mb-2'} variant={'destructive'}>
          <AlertDescription>
            <p>
              Keep in mind, <span className={'font-semibold'}>{typeData?.name}</span> is{' '}
              {typeData?.experimental ? 'experimental' : 'deprecated'} and may not work as expected. Take backups!
            </p>
          </AlertDescription>
        </Alert>
      )}

      <div className={'flex flex-row items-center mb-2 w-full'}>
        <Select value={versionType ?? 'all'} onValueChange={(value) => setParams({ page: 1, type: value })}>
          <SelectTrigger className={'w-[15em]'}>
            <SelectValue placeholder={'All Versions'} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={'stable'}>Stable Versions</SelectItem>
            <SelectItem value={'snapshot'}>Snapshot Versions</SelectItem>
            <SelectItem value={'beta'}>Beta Versions</SelectItem>
            <SelectItem value={'alpha'}>Alpha Versions</SelectItem>
            <SelectItem value={'all'}>All Versions</SelectItem>
          </SelectContent>
        </Select>

        <Select value={effectiveDisplayMode} onValueChange={(value) => setDisplayMode(value)} disabled={mobile}>
          <SelectTrigger className={'w-[11em] ml-2'}>
            <SelectValue placeholder={'Compact'} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={'grid'}>Grid</SelectItem>
            <SelectItem value={'list'}>List</SelectItem>
            <SelectItem value={'compact'}>Compact</SelectItem>
          </SelectContent>
        </Select>

        <Input
          className={'ml-2'}
          placeholder={'Search Version'}
          value={search ?? ''}
          onChange={(e) => setParams({ page: 1, search: e.target.value })}
        />
      </div>

      {totalVersionPages > 1 && <div className={'mb-3'}>{renderVersionPagination('top')}</div>}

      <div
        ref={versionsContainerRef}
        className={
          effectiveDisplayMode === 'grid'
            ? 'grid md:grid-cols-2 grid-cols-1'
            : effectiveDisplayMode === 'list'
              ? 'flex flex-col'
              : mobile
                ? 'flex flex-col'
                : 'grid grid-cols-[repeat(auto-fit,minmax(30rem,1fr))]'
        }
      >
        {!versions ? (
          <>
            <Skeleton className={'h-16 rounded-xl mb-2 mx-1 xl:min-w-120'} />
            <Skeleton className={'h-16 rounded-xl mb-2 mx-1 xl:min-w-120'} />
            <Skeleton className={'h-16 rounded-xl mb-2 mx-1 xl:min-w-120'} />
            <Skeleton className={'h-16 rounded-xl mb-2 mx-1 xl:min-w-120'} />
            <Skeleton className={'h-16 rounded-xl mb-2 mx-1 xl:min-w-120'} />
            <Skeleton className={'h-16 rounded-xl mb-2 mx-1 xl:min-w-120'} />
            <Skeleton className={'h-16 rounded-xl mb-2 mx-1 xl:min-w-120'} />
            <Skeleton className={'h-16 rounded-xl mb-2 mx-1 xl:min-w-120'} />
          </>
        ) : (
          <>
            {versions.map((version) => (
              <Card key={version.id} className={'mb-2 mx-1 p-3 pr-4 xl:min-w-120'}>
                <div className={'flex flex-row items-center justify-between'}>
                  <div className={'flex flex-row items-center'}>
                    <SoftwareIcon icon={typeData?.icon} className={'h-12 w-12 rounded-md'} />
                    <div className={'flex flex-col ml-2'}>
                      <h1 className={'text-xl font-semibold flex flex-row items-center'}>
                        {version.id}
                        <Badge
                          className={'ml-2 md:block hidden'}
                          variant={version.type === 'release' ? 'outline' : 'destructive'}
                        >
                          {version.type.toUpperCase()}
                        </Badge>
                        {version.type !== 'release' && (
                          <ResponsiveTooltip>
                            <Tooltip>
                              <TooltipTrigger>
                                <TriangleAlertIcon size={16} className={'ml-2 text-red-500 md:hidden'} />
                              </TooltipTrigger>
                              <TooltipContent>
                                <p>{version.type.toUpperCase()}</p>
                              </TooltipContent>
                            </Tooltip>
                          </ResponsiveTooltip>
                        )}
                      </h1>
                      <p className={'text-sm text-gray-500'}>
                        {[
                          `${version.builds} Build${version.builds === 1 ? '' : 's'}`,
                          version.latest.artifacts[0] && getRuntimeLabel(version.latest.artifacts[0]),
                          new Date(version.created).toLocaleDateString(),
                        ]
                          .filter(Boolean)
                          .join(', ')}
                      </p>
                    </div>
                  </div>

                  <div className={'flex flex-row items-center'}>
                    <Button variant={'outline'} onClick={() => setBrowse(version.id)} disabled={Boolean(browse)}>
                      <SearchIcon size={16} />
                      Browse
                    </Button>
                  </div>
                </div>
              </Card>
            ))}
            {!versions.length && <p className={'text-center text-gray-500'}>No versions found.</p>}
          </>
        )}
      </div>

      <div className={'pb-2'}>{renderVersionPagination('bottom')}</div>

      <Drawer open={Boolean(browse)} onClose={() => setBrowse(undefined)} setBackgroundColorOnScale={false}>
        <DrawerContent className={'w-full max-w-5xl mx-auto'} onPointerDownOutside={() => setBrowse(undefined)}>
          <DrawerHeader>
            <DrawerTitle>Browse {browse}</DrawerTitle>
          </DrawerHeader>
          <div ref={buildsScrollRef} className={'p-4 h-full max-h-96 overflow-y-auto'}>
            <div className={'mb-3 flex flex-row items-center'}>
              <Input
                placeholder={'Search Build'}
                value={buildSearch ?? ''}
                onChange={(e) => setBuildSearch(e.target.value)}
              />
            </div>

            <div className={'mb-3'}>{renderBuildsHeader()}</div>
            {!browse ? (
              <div className={'h-32'} />
            ) : !builds ? (
              <>
                <Skeleton className={'h-16 rounded-xl mb-2'} />
                <Skeleton className={'h-16 rounded-xl mb-2'} />
                {expectedBuildCount > 2 && <Skeleton className={'h-16 rounded-xl mb-2'} />}
                {expectedBuildCount > 3 && <Skeleton className={'h-16 rounded-xl mb-2'} />}
                {expectedBuildCount > 4 && <Skeleton className={'h-16 rounded-xl mb-2'} />}
              </>
            ) : (
              <>
                {builds.map((build, i) => (
                  <Card key={build.uuid} className={'mb-2 p-3 pr-4'}>
                    <Collapsible defaultOpen={i === 0} className={'group/collapsible-build'}>
                      <div className={'flex flex-row items-center justify-between'}>
                        <div className={'flex flex-row items-center'}>
                          <SoftwareIcon icon={typeData?.icon} className={'h-12 w-12 rounded-md'} />
                          <div className={'flex flex-col ml-2'}>
                            <h1
                              className={'text-xl font-semibold flex md:flex-row flex-col md:items-center items-start'}
                            >
                              {build.name}
                              <Badge
                                className={'ml-2'}
                                variant={['stable', 'recommended'].includes(build.channel) ? 'outline' : 'destructive'}
                              >
                                {build.channel[0].toUpperCase() + build.channel.slice(1)}
                              </Badge>
                            </h1>
                            <p className={'text-sm text-gray-500'}>
                              {build.artifacts.map(getDownloadSize).join(' / ')},{' '}
                              {build.created
                                ? new Date(build.created).toLocaleDateString()
                                : `${build.changes.length} Change${build.changes.length === 1 ? '' : 's'}`}
                            </p>
                          </div>
                        </div>

                        <div className={'flex flex-row items-center'}>
                          {build.changes.length > 0 && (
                            <Popover modal>
                              <PopoverTrigger>
                                <Button variant={'outline'} className={'mr-2 hidden md:flex'}>
                                  <ListIcon size={16} />
                                  Changes
                                </Button>
                              </PopoverTrigger>
                              <PopoverContent align={'start'} className={'max-h-32 overflow-y-scroll'}>
                                <div className={'flex flex-col'}>
                                  {build.changes.map((c, i) => (
                                    <p key={i} className={'text-xs'}>
                                      - {c}
                                    </p>
                                  ))}
                                </div>
                              </PopoverContent>
                            </Popover>
                          )}

                          <Button
                            variant={'outline'}
                            className={'mr-2'}
                            onClick={() => {
                              const params = new URLSearchParams();
                              if (browse) params.set('version', browse);
                              params.set('build', build.uuid);
                              navigate(`/${type}/config?${params.toString()}`);
                            }}
                          >
                            Browse Configs
                          </Button>

                          <CollapsibleTrigger>
                            <Button>
                              Install
                              <ChevronDown
                                size={16}
                                className={'transition-transform group-data-[state=open]/collapsible-build:rotate-180'}
                              />
                            </Button>
                          </CollapsibleTrigger>
                        </div>
                      </div>

                      <CollapsibleContent className={'mt-2 flex flex-row items-end justify-between'}>
                        <div className={'flex flex-col'}>
                          {build.artifacts.map((artifact, i) => (
                            <div key={i} className={'mb-2'}>
                              {artifact.platform && (
                                <h2 className={'text-sm font-semibold'}>{getPlatformLabel(artifact)}</h2>
                              )}

                              {artifact.installation.flat().map((step, i) => (
                                <div key={i} className={'flex flex-row items-center mt-2'}>
                                  {step.type[0].toUpperCase() + step.type.slice(1)}

                                  <div className={'mx-1'} />

                                  {step.type === 'download' && (
                                    <a href={step.url} download>
                                      <Button className={'w-fit'} variant={'outline'}>
                                        <DownloadIcon size={16} />
                                        {step.file}
                                      </Button>
                                    </a>
                                  )}
                                  {step.type === 'remove' && (
                                    <code className={'border rounded-md p-1 px-3 w-fit'}>{step.location}</code>
                                  )}
                                  {step.type === 'unzip' && (
                                    <div className={'flex flex-row items-center'}>
                                      <code className={'border rounded-md p-1 px-3 w-fit'}>{step.file}</code>

                                      <p className={'mx-2'}>to</p>

                                      <code className={'border rounded-md p-1 px-3 w-fit'}>{step.location}</code>

                                      {step.keep && (
                                        <p className={'ml-2 text-sm text-gray-500'}>keeps {step.keep.join(', ')}</p>
                                      )}
                                    </div>
                                  )}
                                </div>
                              ))}
                            </div>
                          ))}
                        </div>

                        {typeData?.kind !== 'server_bedrock' && (
                          <div className={'w-3/5 hidden md:flex flex-row items-center'}>
                            <Input
                              className={'disabled:pointer-events-auto'}
                              value={
                                installScript === 'bash'
                                  ? `bash <(curl -s ${window.location.protocol}//${window.location.hostname}/install.sh) ${build.uuid}`
                                  : `mcvcli install --file=install --build=${build.uuid}`
                              }
                              disabled
                            />
                            <Button
                              variant={'outline'}
                              className={'ml-2'}
                              onClick={() => setInstallScript((prev) => (prev === 'bash' ? 'mcvcli' : 'bash'))}
                            >
                              <RefreshCwIcon size={16} />
                            </Button>
                          </div>
                        )}
                      </CollapsibleContent>
                    </Collapsible>
                  </Card>
                ))}
                {!builds.length && <p className={'text-center text-gray-500'}>No builds found.</p>}
                {isFetchingNextBuildPage && <Skeleton className={'h-16 rounded-xl mb-2'} />}
                <div ref={buildsSentinelRef} className={'h-px w-full'} />
              </>
            )}
          </div>
        </DrawerContent>
      </Drawer>
    </>
  );
}
