// Brands the manual's menu bar: the kinesmith lockup replaces the book title and links back to the landing page, which
// the website serves one level above the manual (the manual lives under manual/). At phone width kinesmith.css shows
// the mark in place of the lockup. The theme list keeps Auto, Light and Dark; kinesmith.css maps mdBook's other themes
// onto these two. The menu bar also links to the SDK's API docs, which the website serves beside the manual at sdk/.

(() => {
    const image = (className, file, width) => {
        const img = document.createElement('img');
        img.className = className;
        img.src = `${path_to_root}assets/${file}`;
        img.alt = '';
        img.width = width;
        img.height = 26;
        return img;
    };

    const brandLink = () => {
        const link = document.createElement('a');
        link.className = 'ksb-brand';
        link.href = `${path_to_root}../`;
        link.title = 'kinesmith home';
        link.setAttribute('aria-label', 'kinesmith home');
        const section = document.createElement('span');
        section.className = 'ksb-section';
        section.textContent = 'Manual';
        link.append(image('ksb-lockup', 'lockup-dark.svg', 133), image('ksb-mark', 'mark.svg', 26), section);
        // The menu title scrolls the page to the top on click; the link should navigate instead.
        link.addEventListener('click', (event) => event.stopPropagation());
        return link;
    };

    const title = document.querySelector('#mdbook-menu-bar .menu-title');
    if (title) {
        title.replaceChildren(brandLink());
    }

    const buttons = document.querySelector('#mdbook-menu-bar .right-buttons');
    if (buttons) {
        const api = document.createElement('a');
        api.className = 'ksb-api';
        api.href = `${path_to_root}../sdk/`;
        api.textContent = 'API docs';
        api.title = 'kinesmith-sdk API docs';
        buttons.prepend(api);
    }

    const coal = document.getElementById('mdbook-theme-coal');
    if (coal) {
        coal.textContent = 'Dark';
    }
})();
