// ============================================
// 🐾 CROM-PET — Frontend Logic
// ============================================

const { listen } = window.__TAURI__.event;

// DOM Elements
const petEl = document.getElementById('pet');
const emojiEl = document.querySelector('.pet-emoji');
const iconEl = document.querySelector('.pet-icon');
const nameEl = document.getElementById('pet-name');
const levelEl = document.getElementById('pet-level');
const xpFillEl = document.getElementById('xp-fill');
const statusDotEl = document.getElementById('status-dot');
const containerEl = document.getElementById('pet-container');

// ============================================
// State
// ============================================
const EMOJIS = {
    idle: '🙂',
    eating: '😋',
    growing: '🦖',
    sick: '🤢',
    dead: '💀',
};

const LEVEL_NAMES = {
    1: 'Ovo',
    2: 'Filhote',
    3: 'Adulto',
    4: 'Lendário',
};

const XP_THRESHOLDS = [0, 100, 500, 2000];

let currentState = {
    status: 'idle',
    level: 1,
    xp: 0,
    serviceName: 'Crom-Pet',
    serviceIcon: '🚀',
};

// ============================================
// Update UI
// ============================================
function updatePet(newState) {
    const prev = { ...currentState };
    Object.assign(currentState, newState);

    // Update status class
    if (prev.status !== currentState.status) {
        petEl.classList.remove('idle', 'eating', 'growing', 'sick', 'dead');
        petEl.classList.add(currentState.status);
        petEl.setAttribute('data-status', currentState.status);
        emojiEl.textContent = EMOJIS[currentState.status] || '🙂';
    }

    // Update level class
    if (prev.level !== currentState.level) {
        petEl.classList.remove('level-1', 'level-2', 'level-3', 'level-4');
        petEl.classList.add(`level-${currentState.level}`);
        levelEl.textContent = `Lv.${currentState.level}`;

        // Level up animation
        if (currentState.level > prev.level) {
            triggerLevelUp();
        }
    }

    // Update XP bar
    updateXPBar();

    // Update service info
    if (currentState.serviceName) {
        nameEl.textContent = currentState.serviceName;
    }
    if (currentState.serviceIcon) {
        iconEl.textContent = currentState.serviceIcon;
    }
}

function updateXPBar() {
    const level = currentState.level;
    const xp = currentState.xp;

    const currentThreshold = XP_THRESHOLDS[level - 1] || 0;
    const nextThreshold = XP_THRESHOLDS[level] || XP_THRESHOLDS[XP_THRESHOLDS.length - 1] * 2;
    const range = nextThreshold - currentThreshold;
    const progress = ((xp - currentThreshold) / range) * 100;

    xpFillEl.style.width = `${Math.min(Math.max(progress, 2), 100)}%`;
}

function updateStatusDot(healthStatus) {
    statusDotEl.classList.remove('warning', 'critical', 'down');
    if (healthStatus && healthStatus !== 'ok') {
        statusDotEl.classList.add(healthStatus);
    }
}

// ============================================
// Animations
// ============================================
function triggerLevelUp() {
    petEl.style.transition = 'none';
    petEl.style.transform = 'scale(1.3)';
    petEl.style.filter = 'brightness(1.5)';

    setTimeout(() => {
        petEl.style.transition = 'all 0.6s cubic-bezier(0.68, -0.55, 0.27, 1.55)';
        petEl.style.transform = 'scale(1)';
        petEl.style.filter = 'brightness(1)';
    }, 100);

    // Flash effect
    createParticles(8);
}

function triggerFeedAnimation() {
    petEl.classList.remove('eating');
    void petEl.offsetWidth; // Force reflow
    petEl.classList.add('eating');
    emojiEl.textContent = EMOJIS.eating;

    createParticles(4);

    // Volta ao estado anterior após animação
    setTimeout(() => {
        if (currentState.status !== 'eating') {
            emojiEl.textContent = EMOJIS[currentState.status] || '🙂';
        }
    }, 2500);
}

function createParticles(count) {
    const particlesEl = document.querySelector('.pet-particles');
    const sparkles = ['✨', '⭐', '💫', '🌟', '💖'];

    for (let i = 0; i < count; i++) {
        const particle = document.createElement('span');
        particle.textContent = sparkles[Math.floor(Math.random() * sparkles.length)];
        particle.style.cssText = `
      position: absolute;
      font-size: 14px;
      pointer-events: none;
      left: ${Math.random() * 100}%;
      top: ${Math.random() * 100}%;
      animation: particle-float 1s ease-out forwards;
      opacity: 1;
    `;
        particlesEl.appendChild(particle);

        setTimeout(() => particle.remove(), 1000);
    }
}

// Inject particle animation
const style = document.createElement('style');
style.textContent = `
  @keyframes particle-float {
    0% { transform: translateY(0) scale(1); opacity: 1; }
    100% { transform: translateY(-40px) scale(0.3); opacity: 0; }
  }
`;
document.head.appendChild(style);

// ============================================
// Casinha Animation (Slide In/Out)
// ============================================
function hideToHome() {
    containerEl.classList.add('hiding');
}

function returnFromHome() {
    containerEl.classList.remove('hiding');
    containerEl.classList.add('entering');
    setTimeout(() => containerEl.classList.remove('entering'), 800);
}

// ============================================
// Click Interaction
// ============================================
petEl.addEventListener('click', () => {
    petEl.classList.add('clicked');
    createParticles(3);
    setTimeout(() => petEl.classList.remove('clicked'), 300);
});

// ============================================
// Tauri Event Listeners
// ============================================
async function initListeners() {
    try {
        // Health status updates
        await listen('status-update', (event) => {
            const data = event.payload;
            console.log('[Pet] Status update:', data);

            updatePet({
                status: data.petStatus || 'idle',
                level: data.level || 1,
                xp: data.xp || 0,
                serviceName: data.service || currentState.serviceName,
                serviceIcon: data.icon || currentState.serviceIcon,
            });

            updateStatusDot(data.status);
        });

        // Fed by extension
        await listen('pet-fed', (event) => {
            const data = event.payload;
            console.log('[Pet] Fed!', data);

            triggerFeedAnimation();
            updatePet({
                xp: data.xp || currentState.xp,
                level: data.level || currentState.level,
            });
        });

        // Hide/Show commands
        await listen('pet-hide', () => hideToHome());
        await listen('pet-show', () => returnFromHome());

        console.log('[Pet] 🐾 Listeners inicializados!');
    } catch (err) {
        console.error('[Pet] Erro ao iniciar listeners:', err);
        // Fallback: modo demo sem Tauri
        startDemoMode();
    }
}

// ============================================
// Demo Mode (quando roda sem Tauri)
// ============================================
function startDemoMode() {
    console.log('[Pet] 🎮 Modo demo ativado');

    const states = ['idle', 'eating', 'growing', 'sick', 'dead'];
    let idx = 0;
    let xp = 0;

    setInterval(() => {
        xp += Math.floor(Math.random() * 10) + 1;
        const level = xp < 100 ? 1 : xp < 500 ? 2 : xp < 2000 ? 3 : 4;

        updatePet({
            status: states[idx % states.length],
            level,
            xp,
        });

        idx++;
    }, 3000);
}

// ============================================
// Init
// ============================================
document.addEventListener('DOMContentLoaded', () => {
    // Set initial state
    updatePet(currentState);
    initListeners();
});
