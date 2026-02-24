// ============================================
// 🐾 Crom-Pet — Content Script
// ============================================
// Detecta interações do usuário na página e
// notifica o background para alimentar o pet.
// ============================================

let interactionCount = 0;
const INTERACTION_THRESHOLD = 5; // Enviar após N interações

function reportInteraction() {
    interactionCount++;

    if (interactionCount >= INTERACTION_THRESHOLD) {
        chrome.runtime.sendMessage({ type: 'interaction' });
        interactionCount = 0;
    }
}

// Detectar scroll (com throttle)
let scrollTimeout;
document.addEventListener('scroll', () => {
    if (!scrollTimeout) {
        scrollTimeout = setTimeout(() => {
            reportInteraction();
            scrollTimeout = null;
        }, 2000);
    }
}, { passive: true });

// Detectar cliques
document.addEventListener('click', () => {
    reportInteraction();
}, { passive: true });

// Detectar digitação
let typingTimeout;
document.addEventListener('keydown', () => {
    if (!typingTimeout) {
        typingTimeout = setTimeout(() => {
            reportInteraction();
            typingTimeout = null;
        }, 3000);
    }
}, { passive: true });

console.log('[Crom-Pet] 📡 Content script ativo em:', window.location.hostname);
