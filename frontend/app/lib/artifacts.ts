import bytes from 'bytes';
import { Artifact } from '~/api/builds/index.ts';

const RUNTIME_NAMES = { java: 'Java', python: 'Python', php: 'PHP' };

const OS_NAMES = { linux: 'Linux', windows: 'Windows', macos: 'macOS', android: 'Android' };

export function getRuntimeLabel({ runtime }: Artifact) {
  return runtime.type === 'native' ? null : `${RUNTIME_NAMES[runtime.type]} ${runtime.version}`;
}

export function getPlatformLabel({ platform }: Artifact) {
  return platform && [OS_NAMES[platform.os], platform.arch, platform.libc].filter(Boolean).join(' ');
}

export function getDownloadSize({ installation }: Artifact) {
  return bytes(
    installation
      .flat()
      .filter((step) => step.type === 'download')
      .reduce((a, c) => a + c.size, 0),
  );
}

export function getStartCommand(
  { platform, runtime, launch }: Artifact,
  { memory, nogui }: { memory: number; nogui: boolean },
) {
  if (launch) {
    const env = Object.entries(launch.env ?? {});
    if (platform?.os !== 'windows')
      return [...env.map(([name, value]) => `${name}=${value}`), ...launch.args].join(' ');

    const [program, ...args] = launch.args;
    return [
      ...env.map(([name, value]) => `$env:${name}='${value}';`),
      program.endsWith('.exe') ? `.\\${program}` : program,
      ...args,
    ].join(' ');
  }
  if (runtime.type !== 'java') return null;

  return [
    `java -Xms${memory}G -Xmx${memory}G`,
    ...(runtime.recommended_flags ?? []),
    '-jar server.jar',
    ...(nogui ? ['nogui'] : []),
  ].join(' ');
}
