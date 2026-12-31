import { ExternalLinkIcon, SearchIcon, TriangleAlertIcon } from 'lucide-react';
import { useQuery } from '@tanstack/react-query';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Link, useLocation, useNavigate, useParams, useSearchParams } from 'react-router';
import { useLocalStorage } from 'usehooks-ts';
import apiGetSoftware from '~/api/software.ts';
import apiGetVersions, { Version } from '~/api/versions.ts';
import SoftwareIcon from '~/components/software-icon.tsx';
import { Alert, AlertDescription } from '~/components/ui/alert.tsx';
import { Badge } from '~/components/ui/badge.tsx';
import { Button } from '~/components/ui/button.tsx';
import { Card } from '~/components/ui/card.tsx';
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
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '~/components/ui/select.tsx';
import { Skeleton } from '~/components/ui/skeleton.tsx';
import { ResponsiveTooltip, Tooltip, TooltipContent, TooltipTrigger } from '~/components/ui/tooltip.tsx';
import { useIsMobile } from '~/hooks/use-mobile.tsx';
import { getRuntimeLabel } from '~/lib/artifacts.ts';
import { isSameTypeId } from '~/lib/utils.ts';

const VERSION_TYPES: Record<string, Version['type']> = {
  stable: 'release',
  snapshot: 'snapshot',
  beta: 'beta',
  alpha: 'alpha',
};

export default function PageTypeVersions() {
  const { type = '' } = useParams<{ type: string }>();
  const location = useLocation();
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
  const versionPage = getNumberParam('page');
  const setVersionPage = (value?: number | null) => setParam('page', value);
  const displayMode = searchParams.get('display') ?? undefined;
  const setDisplayMode = (value?: string | null) => setParam('display', value);
  const [versionsPerPage, setVersionsPerPage] = useLocalStorage<number>('versions-per-page', 24);
  const [hasCustomVersionsPerPage, setHasCustomVersionsPerPage] = useLocalStorage<boolean>(
    'versions-per-page-customized',
    false,
  );
  const [compactColumns, setCompactColumns] = useState(1);
  const versionsContainerRef = useRef<HTMLDivElement>(null);

  const currentVersionPage = Math.max(versionPage ?? 1, 1);
  const effectiveDisplayMode = displayMode ?? (mobile ? 'list' : 'compact');

  useEffect(() => {
    const browse = searchParams.get('browse');
    if (!browse) return;

    const params = new URLSearchParams();
    const buildSearch = searchParams.get('buildSearch');
    if (buildSearch) params.set('search', buildSearch);

    navigate(`/${type}/versions/${encodeURIComponent(browse)}?${params.toString()}`, { replace: true });
  }, [type, searchParams, navigate]);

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

  const versions = versionsResponse?.data;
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

  const typeData = useMemo(() => software?.find((entry) => isSameTypeId(entry.id, type)), [software, type]);

  const totalVersionPages = versionsResponse
    ? Math.max(1, Math.ceil(versionsResponse.total / versionsResponse.per_page))
    : 1;

  useEffect(() => {
    if (versionsResponse && currentVersionPage > totalVersionPages) setParam('page', totalVersionPages);
  }, [versionsResponse, currentVersionPage, totalVersionPages, setParam]);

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

      event.preventDefault();
      if (isPrevKey(event)) {
        setParam('page', event.shiftKey ? 1 : Math.max(1, currentVersionPage - 1));
        return;
      }

      setParam('page', event.shiftKey ? totalVersionPages : currentVersionPage + 1);
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [currentVersionPage, totalVersionPages, setParam]);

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
            setVersionPage(1);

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
                    <Button variant={'outline'} asChild>
                      <Link
                        to={`/${type}/versions/${encodeURIComponent(version.id)}`}
                        state={{ versionsSearch: location.search }}
                      >
                        <SearchIcon size={16} />
                        Browse
                      </Link>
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
    </>
  );
}
