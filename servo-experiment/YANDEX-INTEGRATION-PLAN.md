# Yandex ID and Alice AI integration plan

Status: design specification only. No credentials, OAuth client ID, or AI Studio API key are committed.

This document separates three features that must not be represented as one integration:

1. **Yandex ID sign-in** — identifies a user to YandexRust Privacy and can optionally provide the profile fields the user explicitly authorizes.
2. **Alice AI assistant** — an AI feature called from the browser through an officially supported API.
3. **Yandex web search** — a search provider opened from the address/search bar. This is not the same thing as the Alice AI model API.

## Yandex ID

Yandex documents OAuth 2.0 for third-party applications. The app must be registered in Yandex OAuth as an app for user authorization. The user is redirected to Yandex, reviews the requested permissions, and grants or denies access.

Implementation requirements:

- Register a dedicated Yandex OAuth authorization application for YandexRust Privacy.
- Request only the minimum profile scope needed for sign-in.
- Use the documented authorization-code flow and PKCE where supported by the selected flow.
- Validate the OAuth state value and redirect URI; reject mismatched or expired callbacks.
- Exchange authorization codes in a trusted native component, not in page JavaScript.
- Store tokens using Windows-protected credential storage; never commit tokens, client secrets, or API keys.
- Provide sign-out and a way to revoke/disconnect the account.
- Do not claim that signing in to Yandex automatically signs the user into Yandex services or unlocks paid features.

The app must not imitate Yandex's official login page. The authorization screen must be served by Yandex OAuth.

Official documentation:
- https://yandex.com/dev/id/doc/en/register-client
- https://yandex.com/dev/id/doc/en/access
- https://yandex.com/dev/id/doc/en/codes/code-url
- https://yandex.com/dev/id/doc/en/concepts/ya-oauth-intro

## Alice AI

The public Yandex AI Studio documentation currently describes an API model named `aliceai-llm`, available through the Responses API. This is a supported route to add Alice AI model responses, but it is not proof of access to the consumer Alice app's complete interface, search-grounded answers, history, or subscription features.

Potential integration:

- Add a separate "Alice AI" panel in the browser, not a fake browser tab pretending to be the official Alice service.
- Call the AI Studio Responses API from a trusted backend or a separately secured local service.
- Keep the API key/service-account credentials out of the browser UI, source repository, logs, and installer.
- Show clear loading, error, and usage states; do not send page contents or browsing history without explicit user action.
- Treat model output as untrusted content and keep normal browser navigation separate from AI responses.
- Verify account eligibility, regional availability, quotas, and pricing before enabling the feature for users.

Official documentation:
- https://aistudio.yandex.ru/en/docs/ai-studio/api-ref/authentication
- https://aistudio.yandex.ru/en/docs/ai-studio/quickstart/
- https://aistudio.yandex.ru/en/docs//ai-studio/concepts/generation/models

## Search

The address/search field can offer a search-provider selector. Yandex web search can be the default provider, while direct URLs continue to navigate normally. This does not require pretending that the browser owns or embeds Yandex's private search implementation.

## Release gate

Do not mark these features as implemented until each has been tested end-to-end:

- OAuth consent, successful sign-in, denied consent, expired code, sign-out, and revoked access.
- Secure token storage and confirmation that no credentials appear in source, logs, crash reports, or release assets.
- Alice AI request/response, API failure, timeout, usage/quota handling, and explicit user-controlled submission.
- Search submission, URL navigation, and provider switching.

Until the app has its own registered OAuth client and a securely configured AI Studio credential path, show these integrations as planned/experimental rather than working features.
