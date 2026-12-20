# FrameForge Zero-Key AI Gateway (Cloudflare Workers)

GitHub'da FrameForge'u yayınladığında kullanıcılarının **hiç API anahtarı almadan** doğrudan Qwen 3 / DeepSeek-R1 / Llama 3.3 kullanabilmesi için 30 satırlık ücretsiz proxy sunucusu.

## 2 Dakikada Ücretsiz Yayınlama
1. `npm install -g wrangler` ve `wrangler login`
2. Bu klasörde `wrangler deploy worker.js --name frameforge-ai-gateway`
3. Ücretsiz Groq veya OpenRouter anahtarını sunucuya gizli şifre olarak kaydet:
   ```bash
   wrangler secret put UPSTREAM_API_KEY
   ```
4. Sana verilen `https://frameforge-ai-gateway.<kullanici>.workers.dev` adresini FrameForge'un varsayılan AI endpoint'ine koyduğunda `.exe`'yi indiren **herkes** açtığı saniyede 0 MB disk / 0 MB RAM ile Qwen/DeepSeek kullanır!
