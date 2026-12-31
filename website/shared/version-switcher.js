// Lets readers switch between the versions of the docs. Every version of the
// site loads this one file, including releases that were built long ago, so it
// can only rely on Starlight's `.title-wrapper` and `main` being there.
(async () => {
	const root = new URL('.', document.currentScript.src).pathname;
	const response = await fetch(`${root}versions.json`);
	if (!response.ok) return;
	const { latest, versions } = await response.json();

	// The latest release is at the root, and every version has its own folder.
	const path = location.pathname.slice(root.length);
	const folder = path.split('/')[0];
	const inFolder = versions.some(({ id }) => id === folder);
	const current = versions.find(({ id }) => id === (inFolder ? folder : latest));
	const page = (inFolder ? path.slice(folder.length + 1) : path)
		.replace(/index\.html$/, '')
		.replace(/([^/])$/, '$1/');

	const home = (id) => (id === latest ? root : `${root}${id}/`);
	const urlIn = ({ id, pages }) =>
		pages.includes(page)
			? `${home(id)}${page}${location.hash}`
			: `${home(id)}?missing=${encodeURIComponent(page)}`;

	function addSelect() {
		const select = document.createElement('select');
		select.className = 'version-select';
		select.ariaLabel = 'Version';
		for (const version of versions) {
			const label = version.id === latest ? `${version.id} (latest)` : version.id;
			select.add(new Option(label, version.id, false, version === current));
		}
		select.addEventListener('change', () => {
			location.href = urlIn(versions.find(({ id }) => id === select.value));
		});
		// Going back can restore the page with the other version still picked.
		window.addEventListener('pageshow', () => {
			select.value = current.id;
		});

		const placeholder = document.querySelector('select.version-select');
		if (placeholder) placeholder.replaceWith(select);
		else document.querySelector('.title-wrapper')?.append(select);
	}

	/** Shows `parts`, which are strings and nodes, above the page. */
	function addBanner(...parts) {
		const banner = document.createElement('p');
		banner.className = 'version-banner';
		banner.append(...parts);
		document.querySelector('main')?.prepend(banner);
	}

	function link(text, href) {
		const a = document.createElement('a');
		a.textContent = text;
		a.href = href;
		return a;
	}

	addSelect();

	const latestVersion = versions.find(({ id }) => id === latest);
	const missing = new URLSearchParams(location.search).get('missing');
	if (missing) {
		addBanner(`${current.id} does not have the page "${missing.replace(/\/$/, '')}".`);
	}

	if (!current.pages.includes(page)) {
		// This is the 404 page, which GitHub Pages takes from the root.
		const others = versions.filter(({ pages }) => pages.includes(page));
		if (others.length) {
			const links = others.flatMap((version) => [' ', link(version.id, urlIn(version))]);
			addBanner(`${current.id} does not have this page, but other versions do:`, ...links);
		}
	} else if (current.id === 'master') {
		const latestLink = document.querySelector('.version-banner a');
		if (latestLink) latestLink.href = urlIn(latestVersion);
	} else if (current.id !== latest) {
		addBanner(
			`These docs are for ${current.id}, which is not the latest release. `,
			link(`Go to ${latest}`, urlIn(latestVersion))
		);
	}
})();
