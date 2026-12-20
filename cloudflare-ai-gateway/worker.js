/**
 * FrameForge Zero-Key AI Gateway (Cloudflare Workers Free Tier — 100,000 req/day)
 *
 * When you publish FrameForge on GitHub, deploy this tiny Worker so EVERY user
 * gets instant Qwen / DeepSeek / Gemini AI out-of-the-box with ZERO API key setup!
 *
 * Required Cloudflare Secret:
 *   npx wrangler secret put UPSTREAM_API_KEY
 * Optional Environment Variables (wrangler.toml):
 *   UPSTREAM_URL = "https://openrouter.ai/api/v1/chat/completions" (or Groq / OpenAI)
 *   UPSTREAM_MODEL = "deepseek/deepseek-r1:free" (or "qwen/qwen3-32b")
 */
export default {
  async fetch(request, env) {
    if (request.method === "OPTIONS") {
      return new Response(null, {
        headers: {
          "Access-Control-Allow-Origin": "*",
          "Access-Control-Allow-Methods": "POST, OPTIONS",
          "Access-Control-Allow-Headers": "Content-Type, Authorization",
        },
      });
    }

    if (request.method !== "POST") {
      return new Response(JSON.stringify({ error: "POST only" }), { status: 405 });
    }

    const upstreamUrl =
      env.UPSTREAM_URL || "https://api.groq.com/openai/v1/chat/completions";
    const upstreamModel = env.UPSTREAM_MODEL || "qwen/qwen3-32b";

    const incoming = await request.json();
    const payload = {
      model: upstreamModel,
      temperature: incoming.temperature ?? 0.35,
      response_format: incoming.response_format ?? { type: "json_object" },
      messages: incoming.messages ?? [],
    };

    const resp = await fetch(upstreamUrl, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: `Bearer ${env.UPSTREAM_API_KEY}`,
        "HTTP-Referer": "https://github.com/frameforge",
        "X-Title": "FrameForge AI",
      },
      body: JSON.stringify(payload),
    });

    const text = await resp.text();
    return new Response(text, {
      status: resp.status,
      headers: {
        "Content-Type": "application/json",
        "Access-Control-Allow-Origin": "*",
      },
    });
  },
};
