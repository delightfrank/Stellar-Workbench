export const REPO_URL = 'https://github.com/delightfrank/Stellar-Workbench';
export const RELEASES_URL = 'https://github.com/delightfrank/Stellar-Workbench/releases';
export const LATEST_RELEASE_API =
  'https://api.github.com/repos/delightfrank/Stellar-Workbench/releases/latest';
export const GITEE_REPO_URL = 'https://gitee.com/struggle2025/Stellar-Workbench';
export const GITEE_RELEASES_URL = 'https://gitee.com/struggle2025/Stellar-Workbench/releases';
export const GITEE_LATEST_RELEASE_API =
  'https://gitee.com/api/v5/repos/struggle2025/Stellar-Workbench/releases/latest';

export interface UpdateCheckResult {
  status: 'idle' | 'checking' | 'up-to-date' | 'update-available' | 'error';
  currentVersion: string;
  latestVersion?: string;
  releaseName?: string;
  releaseNotes?: string;
  releaseUrl?: string;
  publishedAt?: string;
  source?: 'gitee' | 'github';
  installerUrls?: string[];
  portableUrls?: string[];
  installerSha256?: string;
  portableSha256?: string;
  errorMessage?: string;
}

/**
 * Extracts SHA-256 checksums for installer (.exe) and portable (.zip) assets
 * from release notes text. Supports formats like:
 * - `Stellar Workbench_1.17.0_x64-setup.exe` SHA256: `<64-hex>`
 * - `<64-hex>  Stellar-Workbench-1.17.0-portable-x64.zip`
 */
export function parseReleaseSha256Map(body: string): {
  installerSha256?: string;
  portableSha256?: string;
} {
  if (!body) return {};
  let installerSha256: string | undefined;
  let portableSha256: string | undefined;
  const lines = body.split(/\r?\n/);
  for (const line of lines) {
    const hashMatch = line.match(/\b([a-fA-F0-9]{64})\b/);
    if (!hashMatch) continue;
    const hash = hashMatch[1].toLowerCase();
    const lower = line.toLowerCase();
    if (!installerSha256 && (lower.includes('setup.exe') || lower.includes('安装包') || lower.includes('installer'))) {
      installerSha256 = hash;
    } else if (!portableSha256 && (lower.includes('portable') || lower.includes('.zip') || lower.includes('便携版'))) {
      portableSha256 = hash;
    }
  }
  return { installerSha256, portableSha256 };
}

export interface ReleaseAssetItem {
  name?: string;
  browser_download_url?: string;
}

export function extractReleaseAssets(assets: ReleaseAssetItem[] = []): {
  installerUrl?: string;
  portableUrl?: string;
} {
  let installerUrl: string | undefined;
  let portableUrl: string | undefined;
  for (const a of assets) {
    const name = (a.name ?? '').toLowerCase();
    const url = (a.browser_download_url ?? '').trim();
    if (!url) continue;
    if (!installerUrl && name.endsWith('.exe') && name.includes('setup')) {
      installerUrl = url;
    } else if (!portableUrl && name.endsWith('.zip') && name.includes('portable')) {
      portableUrl = url;
    }
  }
  return { installerUrl, portableUrl };
}

function parseSemverParts(raw: string): [number, number, number] {
  const cleaned = raw.trim().replace(/^[vV]/, '').split('-')[0] ?? '';
  const parts = cleaned.split('.').map((n) => {
    const parsed = Number.parseInt(n, 10);
    return Number.isFinite(parsed) && parsed >= 0 ? parsed : 0;
  });
  return [parts[0] ?? 0, parts[1] ?? 0, parts[2] ?? 0];
}

/**
 * Compares two semver strings.
 * Returns -1 if current < latest, 0 if equal, 1 if current > latest.
 */
export function compareSemver(current: string, latest: string): number {
  const a = parseSemverParts(current);
  const b = parseSemverParts(latest);
  for (let i = 0; i < 3; i += 1) {
    if (a[i] < b[i]) return -1;
    if (a[i] > b[i]) return 1;
  }
  return 0;
}

interface RawReleasePayload {
  tag_name?: string;
  name?: string;
  body?: string;
  html_url?: string;
  published_at?: string;
  created_at?: string;
  assets?: ReleaseAssetItem[];
}

export async function checkLatestRelease(currentVersion: string): Promise<UpdateCheckResult> {
  const fetchJson = async (url: string, headers: Record<string, string>, timeoutMs: number) => {
    const res = await fetch(url, {
      headers,
      signal: AbortSignal.timeout(timeoutMs),
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return (await res.json()) as RawReleasePayload;
  };

  const [giteeSettled, githubSettled] = await Promise.allSettled([
    fetchJson(GITEE_LATEST_RELEASE_API, {}, 9_000),
    fetchJson(LATEST_RELEASE_API, { Accept: 'application/vnd.github+json' }, 9_000),
  ]);

  const giteeData =
    giteeSettled.status === 'fulfilled' && giteeSettled.value.tag_name?.trim()
      ? giteeSettled.value
      : null;
  const githubData =
    githubSettled.status === 'fulfilled' && githubSettled.value.tag_name?.trim()
      ? githubSettled.value
      : null;

  if (!giteeData && !githubData) {
    return {
      status: 'error',
      currentVersion,
      errorMessage: '无法连接 GitHub 与码云镜像，请检查网络后重试，也可直接前往仓库查看。',
    };
  }

  let primary: RawReleasePayload;
  let primarySource: 'gitee' | 'github';
  if (giteeData && githubData) {
    const cmp = compareSemver(giteeData.tag_name!, githubData.tag_name!);
    if (cmp >= 0) {
      primary = giteeData;
      primarySource = 'gitee';
    } else {
      primary = githubData;
      primarySource = 'github';
    }
  } else if (giteeData) {
    primary = giteeData;
    primarySource = 'gitee';
  } else {
    primary = githubData!;
    primarySource = 'github';
  }

  const tag = primary.tag_name!.trim();
  const latestVersion = tag.replace(/^[vV]/, '');
  const cmp = compareSemver(currentVersion, tag);

  const installerUrls: string[] = [];
  const portableUrls: string[] = [];

  if (giteeData && compareSemver(giteeData.tag_name!, tag) === 0) {
    const ga = extractReleaseAssets(giteeData.assets);
    if (ga.installerUrl) installerUrls.push(ga.installerUrl);
    if (ga.portableUrl) portableUrls.push(ga.portableUrl);
  }
  if (githubData && compareSemver(githubData.tag_name!, tag) === 0) {
    const ha = extractReleaseAssets(githubData.assets);
    if (ha.installerUrl && !installerUrls.includes(ha.installerUrl)) {
      installerUrls.push(ha.installerUrl);
    }
    if (ha.portableUrl && !portableUrls.includes(ha.portableUrl)) {
      portableUrls.push(ha.portableUrl);
    }
  }

  const primaryHashes = parseReleaseSha256Map(primary.body || '');
  const fallbackHashes = parseReleaseSha256Map(
    (primarySource === 'gitee' ? githubData?.body : giteeData?.body) || '',
  );

  return {
    status: cmp < 0 ? 'update-available' : 'up-to-date',
    currentVersion,
    latestVersion,
    releaseName: primary.name || tag,
    releaseNotes: primary.body || '',
    releaseUrl: primary.html_url || (primarySource === 'gitee' ? GITEE_RELEASES_URL : RELEASES_URL),
    publishedAt: (primary.published_at || primary.created_at)?.slice(0, 10),
    source: primarySource,
    installerUrls,
    portableUrls,
    installerSha256: primaryHashes.installerSha256 || fallbackHashes.installerSha256,
    portableSha256: primaryHashes.portableSha256 || fallbackHashes.portableSha256,
  };
}
