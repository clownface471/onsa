// Addresses and languages of the Onsa site, in one place.

/** Where the site itself is published (Cloudflare, see wrangler.jsonc). */
export const SITE = 'https://onsa.mufuyumoku.workers.dev/';

/** Where every download and source link points. No version number: the
 *  download button goes to whatever release is the latest. */
export const REPO = 'https://github.com/clownface471/onsa';
export const LINKS = {
	latest: `${REPO}/releases/latest`,
	releases: `${REPO}/releases`,
	repo: REPO,
	issues: `${REPO}/issues`
};

/** The maker's own sites, in the language of the page that links to them. */
const PORTFOLIO = 'https://myu-porto.mufuyumoku.workers.dev/';
const PYONKURO = 'https://pyonkuro.mufuyumoku.workers.dev/';
export const HOME = {
	en: { portfolio: `${PORTFOLIO}en/`, pyonkuro: `${PYONKURO}en/` },
	id: { portfolio: PORTFOLIO, pyonkuro: PYONKURO },
	ja: { portfolio: `${PORTFOLIO}ja/`, pyonkuro: `${PYONKURO}ja/` }
};

/** The languages, in the order the switcher shows them. The first is the
 *  site's root; the others live in a folder of their own. */
export const LANGUAGES = [
	{ code: 'en', path: '' },
	{ code: 'id', path: 'id/' },
	{ code: 'ja', path: 'ja/' }
];
