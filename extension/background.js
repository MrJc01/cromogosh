// ============================================
// 🐾 Crom-Pet — Background Service Worker
// ============================================

const CROM_PET_URL = 'http://localhost:13370/active';

// Debounce: não enviar mais que 1 ping por domínio a cada 30s
const lastPing = {};
const DEBOUNCE_MS = 30000;

/**
 * Envia ping para o servidor local do Crom-Pet
 */
async function pingCromPet(domain) {
    const now = Date.now();
    if (lastPing[domain] && (now - lastPing[domain]) < DEBOUNCE_MS) {
        return; // Debounce ativo
    }

    lastPing[domain] = now;

    try {
        const resp = await fetch(CROM_PET_URL, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ domain, timestamp: now }),
        });

        if (resp.ok) {
            console.log(`[Crom-Pet] 🍖 Fed: ${domain}`);
        }
    } catch (err) {
        // Servidor não está rodando — silencioso
        console.debug(`[Crom-Pet] Servidor offline: ${err.message}`);
    }
}

/**
 * Extrai domínio de uma URL
 */
function extractDomain(url) {
    try {
        return new URL(url).hostname;
    } catch {
        return null;
    }
}

// Listener: aba ativada
chrome.tabs.onActivated.addListener(async (activeInfo) => {
    try {
        const tab = await chrome.tabs.get(activeInfo.tabId);
        const domain = extractDomain(tab.url);
        if (domain && !domain.startsWith('chrome') && !domain.startsWith('about')) {
            pingCromPet(domain);
        }
    } catch (err) {
        // Tab pode ter fechado
    }
});

// Listener: aba atualizada (navegação)
chrome.tabs.onUpdated.addListener((tabId, changeInfo, tab) => {
    if (changeInfo.status === 'complete' && tab.url) {
        const domain = extractDomain(tab.url);
        if (domain && !domain.startsWith('chrome') && !domain.startsWith('about')) {
            pingCromPet(domain);
        }
    }
});

// Listener: mensagem do content script (interações)
chrome.runtime.onMessage.addListener((msg, sender) => {
    if (msg.type === 'interaction' && sender.tab) {
        const domain = extractDomain(sender.tab.url);
        if (domain) {
            pingCromPet(domain);
        }
    }
});

console.log('[Crom-Pet] 🌐 Extension background worker started');
