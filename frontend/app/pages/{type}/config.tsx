import { useCallback, useEffect, useMemo, useState } from 'react';
import { useParams, useSearchParams } from 'react-router';
import { useQuery } from '@tanstack/react-query';
import apiGetBuildConfigs from '~/api/builds/configs.ts';
import apiGetBuild from '~/api/builds/build.ts';
import apiGetBuilds from '~/api/builds/index.ts';
import apiGetSoftware from '~/api/software.ts';
import apiGetVersions from '~/api/versions.ts';
import ConfigViewer from '~/components/config-viewer.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Select, SelectContent, SelectItem, SelectTrigger } from '~/components/ui/select.tsx';
import { Skeleton } from '~/components/ui/skeleton.tsx';
import SoftwareIcon from '~/components/software-icon.tsx';
import { VersionCombobox } from '~/components/version-combobox.tsx';
import { isSameTypeId } from '~/lib/utils.ts';

const normalizeTypeId = (value?: string) => (value ?? '').trim().toUpperCase();
const isUuid = (value?: string | null) =>
  Boolean(value && /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(value));

export default function PageTypeConfig() {
  const { type } = useParams<{ type: string }>();
  if (!type) return null;
  const normalizedType = normalizeTypeId(type);

  const [searchParams, setSearchParams] = useSearchParams();
  const setParams = useCallback(
    (entries: Record<string, string | null | undefined>) => {
      setSearchParams(
        (prev) => {
          const params = new URLSearchParams(prev);
          for (const [name, value] of Object.entries(entries)) {
            if (value === null || value === undefined || value === '') params.delete(name);
            else params.set(name, value);
          }
          return params;
        },
        { replace: true, preventScrollReset: true },
      );
    },
    [setSearchParams],
  );
  const setParam = useCallback(
    (name: string, value: string | null | undefined) => setParams({ [name]: value }),
    [setParams],
  );

  const browse = searchParams.get('browse') ?? undefined;
  const versionParam = searchParams.get('version') ?? undefined;
  const buildParam = searchParams.get('build') ?? undefined;
  const setBuildParam = (value?: string | null) => setParam('build', value);
  const [location, setLocation] = useState<string | null>(null);

  const { data: software } = useQuery({ queryKey: ['software'], queryFn: () => apiGetSoftware() });

  const { data: defaultVersionData } = useQuery({
    queryKey: ['default-version', normalizedType],
    queryFn: () => apiGetVersions(normalizedType, { page: 1, perPage: 1 }),
  });
  const defaultVersion = defaultVersionData?.data[0]?.id ?? null;

  const selectedVersion = useMemo(() => {
    if (versionParam) return versionParam;
    if (browse && !isUuid(browse)) return browse;
    return defaultVersion;
  }, [versionParam, browse, defaultVersion]);

  useEffect(() => {
    if (!versionParam && selectedVersion) {
      setParam('version', selectedVersion);
    }
  }, [selectedVersion, versionParam, setParam]);

  const { data: buildItems } = useQuery({
    queryKey: ['type-version-builds', normalizedType, selectedVersion],
    queryFn: () => apiGetBuilds(normalizedType, selectedVersion as string, { page: 1, perPage: 200 }),
    enabled: Boolean(selectedVersion),
  });

  const requestedBuildUuid = buildParam ?? (isUuid(browse) ? browse : undefined);
  const isBuildMissing = Boolean(
    requestedBuildUuid && buildItems && !buildItems.data.some((item) => item.uuid === requestedBuildUuid),
  );
  const { data: requestedBuild, isLoading: isRequestedBuildLoading } = useQuery({
    queryKey: ['build', requestedBuildUuid],
    queryFn: () => apiGetBuild(requestedBuildUuid as string),
    enabled: isBuildMissing,
    retry: false,
  });

  const buildOptions = useMemo(
    () => [
      ...(isBuildMissing &&
      requestedBuild &&
      isSameTypeId(requestedBuild.software, type) &&
      [requestedBuild.version_id, requestedBuild.project_version_id, requestedBuild.bedrock_version_id].includes(
        selectedVersion,
      )
        ? [requestedBuild]
        : []),
      ...(buildItems?.data ?? []),
    ],
    [isBuildMissing, requestedBuild, buildItems, type, selectedVersion],
  );

  const selectedBuildUuid = useMemo(() => {
    if (isRequestedBuildLoading) return null;
    if (buildOptions.some((item) => item.uuid === requestedBuildUuid)) return requestedBuildUuid as string;
    return buildOptions[0]?.uuid ?? null;
  }, [isRequestedBuildLoading, requestedBuildUuid, buildOptions]);

  useEffect(() => {
    if (!buildParam && selectedBuildUuid) {
      setParam('build', selectedBuildUuid);
    }
  }, [selectedBuildUuid, buildParam, setParam]);

  const { data: configs } = useQuery({
    queryKey: ['build-configs', selectedBuildUuid],
    queryFn: () => apiGetBuildConfigs(selectedBuildUuid as string),
    enabled: Boolean(selectedBuildUuid),
  });

  const typeData = useMemo(() => software?.find((entry) => isSameTypeId(entry.id, type)), [software, type]);

  const selectedBuild = useMemo(
    () => buildOptions.find((item) => item.uuid === selectedBuildUuid) ?? null,
    [buildOptions, selectedBuildUuid],
  );
  const selectedBuildLabel = selectedBuild ? `${selectedVersion} - ${selectedBuild.name}` : 'Select build';

  return (
    <div className={'flex h-full min-h-0 flex-col overflow-hidden'}>
      <div className={'mb-2 flex shrink-0 items-center justify-between gap-4'}>
        <div className={'min-w-0'}>
          <h1 className={'truncate text-2xl font-semibold'}>{typeData?.name ?? type}</h1>
          <p className={'text-sm text-muted-foreground'}>
            {selectedBuildUuid
              ? `${configs?.length ?? 0} file${configs?.length !== 1 ? 's' : ''} for selected build`
              : 'Select a version and build to view configs'}
          </p>
        </div>

        <div className={'grid w-full max-w-xl grid-cols-1 gap-2 sm:grid-cols-2'}>
          <VersionCombobox
            type={normalizedType}
            value={selectedVersion ?? ''}
            onChange={(value) => setParams({ version: value, build: null })}
            placeholder={'Select version'}
            triggerClassName={'w-full'}
          />

          <Select value={selectedBuildUuid ?? undefined} onValueChange={setBuildParam}>
            <SelectTrigger className={'w-full'}>
              <div className={'flex min-w-0 items-center gap-2 text-left'}>
                <SoftwareIcon icon={typeData?.icon} name={typeData?.name} className={'h-5 w-5 rounded-md'} />
                <span className={'truncate'}>{selectedBuildLabel}</span>
              </div>
            </SelectTrigger>
            <SelectContent position={'popper'}>
              {buildOptions.map((build) => (
                <SelectItem key={build.uuid} value={build.uuid}>
                  {selectedVersion} - {build.name}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      </div>

      {!software ||
      !defaultVersionData ||
      (selectedVersion && !buildItems) ||
      isRequestedBuildLoading ||
      (selectedBuildUuid && !configs) ? (
        <div className={'w-full'}>
          <Skeleton className={'mb-2 h-16 w-full rounded-xl'} />
          <Skeleton className={'mb-2 h-16 w-full rounded-xl'} />
          <Skeleton className={'mb-2 h-16 w-full rounded-xl'} />
        </div>
      ) : !selectedBuildUuid ? (
        <Card className={'p-6 text-sm text-muted-foreground'}>No builds available for this version.</Card>
      ) : (
        <ConfigViewer configs={configs ?? []} location={location} onLocationChange={setLocation} />
      )}
    </div>
  );
}
