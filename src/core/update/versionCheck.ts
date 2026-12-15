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
  errorMessage?: string;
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

export async function checkLatestRelease(currentVersion: string): Promise<UpdateCheckResult> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 10_000);

  try {
    const res = await fetch(LATEST_RELEASE_API, {
      headers: { Accept: 'application/vnd.github+json' },
      signal: controller.signal,
    });

    if (!res.ok) {
      return {
        status: 'error',
        currentVersion,
        errorMessage: `GitHub 返回状态 ${res.status}，请稍后重试或直接前往仓库查看。`,
      };
    }

    const data = (await res.json()) as {
      tag_name?: string;
      name?: string;
      body?: string;
      html_url?: string;
      published_at?: string;
    };

    const tag = (data.tag_name ?? '').trim();
    if (!tag) {
      return {
        status: 'error',
        currentVersion,
        errorMessage: '未获取到有效版本号，请直接前往仓库查看。',
      };
    }

    const latestVersion = tag.replace(/^[vV]/, '');
    const cmp = compareSemver(currentVersion, tag);

    return {
      status: cmp < 0 ? 'update-available' : 'up-to-date',
      currentVersion,
      latestVersion,
      releaseName: data.name || tag,
      releaseNotes: data.body || '',
      releaseUrl: data.html_url || RELEASES_URL,
      publishedAt: data.published_at ? data.published_at.slice(0, 10) : undefined,
    };
  } catch {
    try {
      const giteeRes = await fetch(GITEE_LATEST_RELEASE_API, {
        signal: AbortSignal.timeout(8_000),
      });
      if (giteeRes.ok) {
        const gData = (await giteeRes.json()) as {
          tag_name?: string;
          name?: string;
          body?: string;
          created_at?: string;
        };
        const gTag = (gData.tag_name ?? '').trim();
        if (gTag) {
          const latestVersion = gTag.replace(/^[vV]/, '');
          const cmp = compareSemver(currentVersion, gTag);
          return {
            status: cmp < 0 ? 'update-available' : 'up-to-date',
            currentVersion,
            latestVersion,
            releaseName: gData.name || gTag,
            releaseNotes: gData.body || '',
            releaseUrl: GITEE_RELEASES_URL,
            publishedAt: gData.created_at ? gData.created_at.slice(0, 10) : undefined,
          };
        }
      }
    } catch {
      // Ignore fallback error
    }
    return {
      status: 'error',
      currentVersion,
      errorMessage: '无法连接 GitHub 与码云镜像，请检查网络后重试，也可直接前往仓库查看。',
    };
  } finally {
    clearTimeout(timer);
  }
}
