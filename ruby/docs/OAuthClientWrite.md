# LumoAuthApiClient::OAuthClientWrite

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **name** | **String** |  | [optional] |
| **redirect_uris** | **Array&lt;String&gt;** | https, an http loopback address, or a custom native scheme. | [optional] |
| **scopes** | **Array&lt;String&gt;** |  | [optional] |
| **grant_types** | **Array&lt;String&gt;** | At least one grant type. urn:openid:params:grant-type:ciba goes together with cibaEnabled. | [optional] |
| **is_confidential** | **Boolean** | false makes a public client (no secret, PKCE). | [optional] |
| **requires_pkce** | **Boolean** |  | [optional] |
| **ciba_enabled** | **Boolean** | Needs a confidential client and the ciba plan feature. When it is not sent, the CIBA grant type in grantTypes turns it on, and a list without it turns it off for a client that had it. | [optional] |
| **allowed_origins** | **Array&lt;String&gt;** | Browser CORS origins: http or https, a host, no path, query or fragment. Stored as scheme://host[:port]. | [optional] |
| **post_logout_redirect_uris** | **Array&lt;String&gt;** | Addresses that the end-session endpoint may return to (post_logout_redirect_uri). Same schemes as redirectUris. | [optional] |
| **frontchannel_logout_uri** | **String** | OIDC Front-Channel Logout 1.0: scheme, host and port of a redirect URI, no fragment. | [optional] |
| **backchannel_logout_uri** | **String** | OIDC Back-Channel Logout 1.0: an https address without a fragment. Logout tokens are sent only to public addresses. | [optional] |
| **gdpr_webhook_url** | **String** | https address that receives a POST request when the data of a user of this client was erased, corrected or restricted (GDPR Article 19). The notice names the user id only. Sent only to public addresses. | [optional] |
| **gdpr_contact_email** | **String** | Mailbox for the same notices, used when gdprWebhookUrl is not set. | [optional] |
| **access_token_format** | **String** | Format of the access tokens that the client receives. | [optional] |
| **token_endpoint_auth_method** | **String** | How the client authenticates at the token endpoint. client_secret_post is stored as client_secret_basic (both are accepted). A public client cannot use private_key_jwt; with a secret method it is stored as none. private_key_jwt needs jwksUri or jwks. | [optional] |
| **jwks_uri** | **String** | https address of the client&#39;s public keys. | [optional] |
| **jwks** | **Hash&lt;String, Object&gt;** | The client&#39;s public keys, inline (a JWKS with public keys only). | [optional] |
| **fapi_mode** | **String** | FAPI 2.0 security profile (plan feature fapi). A profile needs private_key_jwt with keys, or attestation-based client authentication, requires PAR and DPoP and turns requirePar and dpopBoundAccessTokens on. Setting it to disabled turns both off again unless the same request sets them. | [optional] |
| **require_par** | **Boolean** | Require pushed authorization requests (RFC 9126). | [optional] |
| **dpop_bound_access_tokens** | **Boolean** | Require DPoP-bound access tokens (RFC 9449; plan feature dpop). | [optional] |
| **attestation_based_auth_enabled** | **Boolean** | Attestation-based client authentication; needs attesterIssuer and attesterJwksUri. | [optional] |
| **attester_issuer** | **String** |  | [optional] |
| **attester_jwks_uri** | **String** | https address of the attester&#39;s public keys. | [optional] |
| **token_exchange_enabled** | **Boolean** | Allow token exchange (RFC 8693) for this client. | [optional] |
| **audience_uris** | **Array&lt;String&gt;** | Resource indicators (RFC 8707) that the client may request with resource: https (http for localhost and private networks), no fragment. An entry that ends with / also allows the addresses below it. null or [] &#x3D; any. | [optional] |
| **authorization_details_types** | **Array&lt;String&gt;** | The organization&#39;s authorization details types (RFC 9396) that the client may request with authorization_details in a user sign-in. Only types that the organization defined; null or [] &#x3D; none. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::OAuthClientWrite.new(
  name: Acme Shop,
  redirect_uris: [&quot;https://shop.example.com/callback&quot;],
  scopes: [&quot;openid&quot;,&quot;profile&quot;,&quot;email&quot;],
  grant_types: [&quot;authorization_code&quot;,&quot;refresh_token&quot;],
  is_confidential: null,
  requires_pkce: null,
  ciba_enabled: null,
  allowed_origins: [&quot;https://shop.example.com&quot;],
  post_logout_redirect_uris: [&quot;https://shop.example.com/&quot;],
  frontchannel_logout_uri: https://shop.example.com/logout/frontchannel,
  backchannel_logout_uri: https://shop.example.com/logout/backchannel,
  gdpr_webhook_url: https://shop.example.com/privacy/notices,
  gdpr_contact_email: privacy@shop.example.com,
  access_token_format: null,
  token_endpoint_auth_method: null,
  jwks_uri: null,
  jwks: null,
  fapi_mode: null,
  require_par: null,
  dpop_bound_access_tokens: null,
  attestation_based_auth_enabled: null,
  attester_issuer: null,
  attester_jwks_uri: null,
  token_exchange_enabled: null,
  audience_uris: [&quot;https://api.example.com/&quot;],
  authorization_details_types: [&quot;payment_initiation&quot;]
)
```

