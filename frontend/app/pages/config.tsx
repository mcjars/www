import { FileText, FolderOpen } from 'lucide-react';
import { useMemo, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import apiGetConfigs, { ConfigItem } from '~/api/configs/index.ts';
import apiGetSoftware from '~/api/software.ts';
import SoftwareIcon from '~/components/software-icon.tsx';
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from '~/components/ui/accordion.tsx';
import { Badge } from '~/components/ui/badge.tsx';
import { Card } from '~/components/ui/card.tsx';
import { Skeleton } from '~/components/ui/skeleton.tsx';

type TreeNode = {
  folders: Record<string, TreeNode>;
  files: ConfigItem[];
};

const normalizeLocation = (value?: string) => (value ?? '').trim().replace(/\/+/g, '/');

const buildTree = (list: ConfigItem[]) => {
  const root: TreeNode = { folders: {}, files: [] };

  for (const config of list) {
    const location = normalizeLocation(config.location);
    if (!location) continue;

    const parts = location.split('/').filter(Boolean);
    let node = root;

    for (let index = 0; index < parts.length; index++) {
      const part = parts[index];
      const isLeaf = index === parts.length - 1;

      if (isLeaf) {
        node.files.push(config);
      } else {
        node.folders[part] = node.folders[part] ?? { folders: {}, files: [] };
        node = node.folders[part];
      }
    }
  }

  const sortNode = (node: TreeNode) => {
    node.files.sort((a, b) => normalizeLocation(a.location).localeCompare(normalizeLocation(b.location)));
    for (const child of Object.values(node.folders)) {
      sortNode(child);
    }
  };

  sortNode(root);
  return root;
};

const getNodeFileCount = (node: TreeNode): number => {
  let count = node.files.length;
  for (const child of Object.values(node.folders)) {
    count += getNodeFileCount(child);
  }
  return count;
};

const renderTreeNode = (node: TreeNode, depth: number, path: string, setSelected: (value: ConfigItem) => void) => {
  const folderEntries = Object.entries(node.folders).sort(([a], [b]) => a.localeCompare(b));

  return (
    <div className={'w-full'}>
      {folderEntries.length > 0 && (
        <Accordion
          type={'multiple'}
          className={'w-full'}
          defaultValue={folderEntries.map(([folderName]) => `${path}/${folderName}`)}
        >
          {folderEntries.map(([folderName, childNode]) => {
            const folderPath = path ? `${path}/${folderName}` : folderName;
            const fileCount = getNodeFileCount(childNode);

            return (
              <AccordionItem key={folderPath} value={folderPath} className={'border-none'}>
                <AccordionTrigger className={'px-0 py-0 hover:no-underline'}>
                  <div
                    className={'flex w-full items-center justify-between gap-3 rounded-lg px-2 py-2 hover:bg-accent/10'}
                    style={{ paddingLeft: depth * 16 }}
                  >
                    <div className={'flex min-w-0 items-center gap-3'}>
                      <div
                        className={
                          'flex h-8 w-8 ml-2 items-center justify-center rounded-md border border-border/60 bg-muted/40 text-muted-foreground'
                        }
                      >
                        <FolderOpen size={14} className={'shrink-0'} />
                      </div>
                      <div className={'min-w-0'}>
                        <p className={'truncate font-medium'}>{folderName}</p>
                      </div>
                    </div>

                    <div className={'mr-2 flex shrink-0 items-center gap-2'}>
                      <Badge variant={'secondary'}>{fileCount}</Badge>
                    </div>
                  </div>
                </AccordionTrigger>

                <AccordionContent className={'pt-1 pb-2'}>
                  <div className={'space-y-1'}>{renderTreeNode(childNode, depth + 1, folderPath, setSelected)}</div>
                </AccordionContent>
              </AccordionItem>
            );
          })}
        </Accordion>
      )}

      <div className={'space-y-1'}>
        {node.files.map((config) => {
          const location = normalizeLocation(config.location);
          const parts = location.split('/').filter(Boolean);
          const fileName = parts.length > 0 ? parts[parts.length - 1] : location;

          return (
            <div
              key={config.uuid}
              role={'button'}
              tabIndex={0}
              onClick={() => setSelected(config)}
              onKeyDown={(event) => {
                if (event.key === 'Enter' || event.key === ' ') {
                  event.preventDefault();
                  setSelected(config);
                }
              }}
              className={
                'group w-full cursor-pointer touch-pan-y rounded-lg px-2 py-2 transition-colors hover:bg-accent/10'
              }
              style={{ paddingLeft: depth * 16 }}
            >
              <div className={'flex items-center justify-between gap-3'}>
                <div className={'min-w-0 flex items-center gap-3'}>
                  <div
                    className={
                      'flex h-8 w-8 ml-2 items-center justify-center rounded-md border border-border/60 bg-muted/40 text-muted-foreground group-hover:bg-muted'
                    }
                  >
                    <FileText size={14} className={'shrink-0'} />
                  </div>
                  <div className={'min-w-0'}>
                    <p className={'truncate font-medium'}>{fileName || config.location}</p>
                  </div>
                </div>

                <div className={'shrink-0 flex items-center gap-2'}>
                  <Badge variant={'outline'}>{config.format.toUpperCase()}</Badge>
                  <Badge variant={'secondary'}>{config.values} values</Badge>
                </div>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};

export default function PageConfig() {
  const { data: software } = useQuery({ queryKey: ['software'], queryFn: () => apiGetSoftware() });

  const { data: configs } = useQuery({ queryKey: ['configs'], queryFn: () => apiGetConfigs() });

  const [, setSelected] = useState<ConfigItem | null>(null); // 'selected' unused for now; keep setter for future drawer

  const typeTrees = useMemo(() => {
    const grouped: Record<string, ConfigItem[]> = {};

    for (const config of configs ?? []) {
      for (const id of new Set([config.software, ...config.used_by])) {
        grouped[id] = grouped[id] ?? [];
        grouped[id].push(config);
      }
    }

    const trees: Record<string, TreeNode> = {};
    for (const [typeId, list] of Object.entries(grouped)) {
      trees[typeId] = buildTree(list);
    }

    return trees;
  }, [configs]);

  return (
    <div>
      <div className={'mb-4 flex items-center justify-between'}>
        <div>
          <h1 className={'text-2xl font-semibold'}>Configs</h1>
          <p className={'text-muted-foreground text-sm'}>
            {configs ? `${configs.length} configs loaded` : 'Loading configs...'}
          </p>
        </div>
      </div>

      {!configs || !software ? (
        <div className={'w-full'}>
          <Skeleton className={'mb-2 h-16 w-full rounded-xl'} />
          <Skeleton className={'mb-2 h-16 w-full rounded-xl'} />
          <Skeleton className={'mb-2 h-16 w-full rounded-xl'} />
          <Skeleton className={'mb-2 h-16 w-full rounded-xl'} />
        </div>
      ) : (
        <Accordion type={'multiple'} defaultValue={software.map(({ id }) => id)} className={'w-full'}>
          {software.map((type) => {
            const tree = typeTrees[type.id] ?? { folders: {}, files: [] };
            const fileCount = getNodeFileCount(tree);

            return (
              <Card key={type.id} className={'mb-2 overflow-hidden p-0'}>
                <AccordionItem value={type.id} className={'border-none'}>
                  <AccordionTrigger className={'px-4 py-0 hover:no-underline'}>
                    <div className={'flex w-full items-center justify-between gap-3 mb-2 mt-2'}>
                      <div className={'flex min-w-0 items-center gap-3'}>
                        <SoftwareIcon icon={type.icon} name={type.name} className={'h-10 w-10 rounded-md'} />
                        <div className={'min-w-0'}>
                          <p className={'truncate font-bold'}>{type.name}</p>
                        </div>
                      </div>

                      <div className={'mr-2 flex shrink-0 items-center gap-2'}>
                        <Badge variant={'secondary'}>{fileCount}</Badge>
                      </div>
                    </div>
                  </AccordionTrigger>

                  <AccordionContent className={'border-t px-2 py-2'}>
                    <div className={'space-y-1'}>{renderTreeNode(tree, 0, type.id, setSelected)}</div>
                  </AccordionContent>
                </AccordionItem>
              </Card>
            );
          })}
        </Accordion>
      )}

      {/*
			<Drawer
				open={Boolean(selected)}
				onOpenChange={(isOpen) => {
					if (!isOpen) setSelected(null)
				}}
				shouldScaleBackground={false}
			>
				<DrawerContent className={"mx-auto w-full max-w-2xl"}>
					<DrawerHeader>
						<DrawerTitle>{selected ? normalizeLocation(selected.location) : "Config details"}</DrawerTitle>
					</DrawerHeader>
					<div className={"space-y-2 px-4 pb-6"}>
						{selected ? (
							<>
								<p className={"text-sm"}><strong>UUID:</strong> {selected.uuid}</p>
								<p className={"text-sm"}><strong>Format:</strong> {selected.format}</p>
								<p className={"text-sm"}><strong>Builds:</strong> {selected.builds}</p>
								<p className={"text-sm"}><strong>Values:</strong> {selected.values}</p>
								<p className={"text-sm"}><strong>Types:</strong> {selected.used_by.join(", ") || "Unknown"}</p>
							</>
						) : null}
					</div>
				</DrawerContent>
			</Drawer>
			*/}
    </div>
  );
}
