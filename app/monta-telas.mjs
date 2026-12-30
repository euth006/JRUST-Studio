// Monta a cópia do programa usada nos testes de tela: igual ao app, mas com a porta que deixa o teste
// usar a janela e com identidade própria, para não tocar no JRUST instalado. Nunca vai para o instalador.
import { execSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
const { app } = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));
app.windows[0].additionalBrowserArgs = '--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required --remote-debugging-port=9222 --remote-allow-origins=*';
mkdirSync('src-tauri/target', { recursive: true });
writeFileSync('src-tauri/target/telas.json', JSON.stringify({ identifier: 'studio.jrust.telas', app: { windows: app.windows } }));
execSync('npx tauri build --debug --no-bundle --config src-tauri/target/telas.json', { stdio: 'inherit' });
