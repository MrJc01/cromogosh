# 🐾 Crom-Pet — Planejamento do Produto

## Visão Geral

**Crom-Pet** (codinome *Status-Gotchi*) transforma monitoramento de infraestrutura em uma experiência gamificada e visual. Um bichinho virtual vive na área de trabalho do Linux Mint e reflete em tempo real a saúde dos seus serviços (APIs, sites, microsserviços).

> **Filosofia:** Local-first, low-resource, minimalista.

---

## Personas de Status

| Estado | Emoji | Cor | Gatilho Técnico |
|---|---|---|---|
| **Idle** (Parado) | 🙂 | 🟦 Azul | Serviço online, nenhuma aba aberta |
| **Eating** (Comendo) | 😋 | 🟩 Verde | Usuário interagindo via extensão |
| **Growing** (Crescendo) | 🦖 | 🟧 Laranja | Uptime longo ou muito tráfego |
| **Sick** (Doente) | 🤢 | 🟨 Amarelo | Latência > 500ms ou warnings |
| **Dead** (Caído) | 💀 | ⬛ Preto | HTTP 5xx ou serviço inacessível |

---

## Mecânicas de Jogo

### Fome
O pet precisa que você **use** o serviço monitorado para crescer. Cada interação detectada pela extensão do browser alimenta o bichinho com XP.

### Evolução
Upgrades visuais progressivos baseados em uptime acumulado:
- **Nível 1 (Ovo):** Quadrado 48×48, emoji básico
- **Nível 2 (Filhote):** Quadrado 64×64, animação de piscar
- **Nível 3 (Adulto):** Quadrado 80×80, partículas ao redor
- **Nível 4 (Lendário):** Quadrado 96×96, aura brilhante

### Comportamento de Casinha
Quando o site monitorado fecha no browser, o pet **corre para a lateral da tela** com animação de `translateX` e se esconde. Quando o site reabre, ele retorna correndo.

### Wallpaper Dinâmico (Opcional)
O fundo da área de trabalho pode mudar de cor conforme a saúde geral de todos os pets:
- ✅ Tudo OK → wallpaper padrão
- ⚠️ Algum doente → tom amarelado
- 🚨 Serviço caiu → tom avermelhado

---

## Público-Alvo
Desenvolvedores, DevOps e entusiastas que querem monitorar seus serviços de forma divertida e não-intrusiva.
