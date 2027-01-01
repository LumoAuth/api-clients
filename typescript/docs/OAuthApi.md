# OAuthApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**authorize**](#authorize) | **GET** /orgs/{orgId}/api/v1/oauth/authorize | OAuth 2.1 / OIDC authorization endpoint|
|[**backchannelAuthorize**](#backchannelauthorize) | **POST** /orgs/{orgId}/api/v1/oauth/bc-authorize | CIBA backchannel authentication request|
|[**checkEmailFirst**](#checkemailfirst) | **POST** /orgs/{orgId}/api/v1/oauth/check-email | Sign-in methods for an email-first form|
|[**deviceAuthorization**](#deviceauthorization) | **POST** /orgs/{orgId}/api/v1/oauth/device_authorization | Device authorization request (RFC 8628)|
|[**getClientConfiguration**](#getclientconfiguration) | **GET** /orgs/{orgId}/api/v1/connect/register/{clientId} | Read a dynamically registered client (RFC 7592 / OIDC DCR §4)|
|[**getDeviceVerification**](#getdeviceverification) | **GET** /orgs/{orgId}/api/v1/oauth/device | Device verification page (RFC 8628 §3.3)|
|[**getOrgSelection**](#getorgselection) | **GET** /orgs/{orgId}/api/v1/oauth/org-select | Organization selector page|
|[**introspect**](#introspect) | **POST** /orgs/{orgId}/api/v1/oauth/introspect | Token introspection (RFC 7662)|
|[**par**](#par) | **POST** /orgs/{orgId}/api/v1/oauth/par | Pushed authorization request (RFC 9126)|
|[**registerClient**](#registerclient) | **POST** /orgs/{orgId}/api/v1/connect/register | Dynamic client registration (RFC 7591 / OIDC DCR)|
|[**requestMagicLink**](#requestmagiclink) | **POST** /orgs/{orgId}/api/v1/oauth/magic-link | Request a sign-in link by email|
|[**revoke**](#revoke) | **POST** /orgs/{orgId}/api/v1/oauth/revoke | Token revocation (RFC 7009)|
|[**socialCallback**](#socialcallback) | **GET** /orgs/{orgId}/api/v1/oauth/social/{provider}/callback | Social / enterprise identity-provider callback|
|[**socialCallbackPost**](#socialcallbackpost) | **POST** /orgs/{orgId}/api/v1/oauth/social/{provider}/callback | Social / enterprise identity-provider callback (form_post)|
|[**socialLogin**](#sociallogin) | **GET** /orgs/{orgId}/api/v1/oauth/social/{provider} | Start social / enterprise identity-provider login|
|[**submitAuthorization**](#submitauthorization) | **POST** /orgs/{orgId}/api/v1/oauth/authorize | OAuth 2.1 / OIDC authorization endpoint (form submission)|
|[**submitDeviceVerification**](#submitdeviceverification) | **POST** /orgs/{orgId}/api/v1/oauth/device | Submit device verification|
|[**submitLoginJson**](#submitloginjson) | **POST** /orgs/{orgId}/api/v1/oauth/login/json | Programmatic (JSON) login for the authorization flow|
|[**submitOrgSelection**](#submitorgselection) | **POST** /orgs/{orgId}/api/v1/oauth/org-select | Submit organization selection|
|[**token**](#token) | **POST** /orgs/{orgId}/api/v1/oauth/token | OAuth 2.1 token endpoint|

# **authorize**
> string authorize()

Browser-facing: validates the authorization request (query parameters, request object or PAR request_uri), renders the hosted login / consent pages and finally delivers the authorization response (code, state, iss, session_state — or a JARM JWT) to the client\'s redirect_uri in the requested response_mode. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.authorize(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**string**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | HTML page: the hosted login page, the consent page, the auto-submitting form for response_mode&#x3D;form_post, or an error page (unrecoverable requests are rendered as HTML errors instead of redirecting). |  -  |
|**303** | Authorization response delivered to the client\&#39;s redirect_uri in the query (default) or fragment, carrying code, state and iss (or error / error_description) — JARM modes carry a single response JWT. A session_state cookie accompanies successful responses. |  * Location -  <br>  |
|**302** | Interstitial redirect: to the hosted login page, a social identity provider, the MFA / step-up challenge, the organization selector, or to logout for prompt&#x3D;login. |  * Location -  <br>  |
|**400** | HTML error page for malformed requests (unknown client, unregistered redirect_uri, invalid request object, …). |  -  |
|**429** | too_many_requests (JSON); Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **backchannelAuthorize**
> BackchannelAuthorizeResponse backchannelAuthorize()

OpenID Connect Client-Initiated Backchannel Authentication (CIBA Core §7). Classic CIBA: an authenticated client identifies the end user with login_hint / id_token_hint / login_hint_token. Agent-initiated CIBA: an agent (Authorization: Bearer with its agent credential, optionally on behalf of a CIBA-enabled client via agent_id) asks a user to approve RFC 9396 authorization_details. Poll the token endpoint with grant_type=urn:openid:params:grant-type:ciba and the returned auth_req_id.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let scope: string; // (default to undefined)
let loginHint: string; // (optional) (default to undefined)
let loginHintToken: string; // (optional) (default to undefined)
let idTokenHint: string; // (optional) (default to undefined)
let bindingMessage: string; // (optional) (default to undefined)
let acrValues: string; // (optional) (default to undefined)
let requestedExpiry: number; //Seconds. An application\\\'s request: only shortens the lifetime, which is 120 s; at least 30. An agent-initiated request: 30 to 600, default 300. A value outside the range is moved into it, not refused. (optional) (default to undefined)
let clientNotificationToken: string; // (optional) (default to undefined)
let authorizationDetails: string; // (optional) (default to undefined)
let clientId: string; //Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional) (default to undefined)
let clientSecret: string; //client_secret_post (optional) (default to undefined)
let clientAssertionType: string; // (optional) (default to undefined)
let clientAssertion: string; //private_key_jwt (RFC 7523) (optional) (default to undefined)

const { status, data } = await apiInstance.backchannelAuthorize(
    orgId,
    scope,
    loginHint,
    loginHintToken,
    idTokenHint,
    bindingMessage,
    acrValues,
    requestedExpiry,
    clientNotificationToken,
    authorizationDetails,
    clientId,
    clientSecret,
    clientAssertionType,
    clientAssertion
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **scope** | [**string**] |  | defaults to undefined|
| **loginHint** | [**string**] |  | (optional) defaults to undefined|
| **loginHintToken** | [**string**] |  | (optional) defaults to undefined|
| **idTokenHint** | [**string**] |  | (optional) defaults to undefined|
| **bindingMessage** | [**string**] |  | (optional) defaults to undefined|
| **acrValues** | [**string**] |  | (optional) defaults to undefined|
| **requestedExpiry** | [**number**] | Seconds. An application\\\&#39;s request: only shortens the lifetime, which is 120 s; at least 30. An agent-initiated request: 30 to 600, default 300. A value outside the range is moved into it, not refused. | (optional) defaults to undefined|
| **clientNotificationToken** | [**string**] |  | (optional) defaults to undefined|
| **authorizationDetails** | [**string**] |  | (optional) defaults to undefined|
| **clientId** | [**string**] | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | (optional) defaults to undefined|
| **clientSecret** | [**string**] | client_secret_post | (optional) defaults to undefined|
| **clientAssertionType** | [**string**] |  | (optional) defaults to undefined|
| **clientAssertion** | [**string**] | private_key_jwt (RFC 7523) | (optional) defaults to undefined|


### Return type

**BackchannelAuthorizeResponse**

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Authentication request accepted (CIBA Core §7.3). The hint is never confirmed: an unknown user yields an unstored auth_req_id of the same shape. interval is present for poll and ping delivery modes (always for agent-initiated requests). |  -  |
|**400** | invalid_request (also for more than one client authentication method; an agent\&#39;s Bearer / DPoP credential next to the application\&#39;s credentials is not a second one), unauthorized_client (CIBA not enabled for the client or plan, or agent_id named but not authenticated by that agent), invalid_scope, missing_user_code / invalid_user_code or invalid_authorization_details (CIBA Core §13). |  -  |
|**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. |  * WWW-Authenticate -  <br>  |
|**403** | access_denied. Agent profile: the organization switched agent-initiated requests off, the agent may not act on behalf of users, the plan has no just-in-time agent permissions (with feature and upgrade), or an authorization policy denies the request for this agent. plan_limit_reached (with limit, included and current): the plan\&#39;s monthly number of agent requests that wait for a person is used. Each of these is decided before the user is looked up, so the answer is the same for every hint. A refusal that depends on the user (an inactive account, a user outside the audience of the agent) is never an error: it is answered with 200 like an unknown user, and the reason is in the audit log. |  -  |
|**429** | too_many_requests (rate limit exceeded; Retry-After names the seconds to wait), or slow_down when the target user already has too many pending requests. Agent profile: limit_exceeded when a limit rule refuses the request (with limit and retry_after), and too_many_pending_approvals when the agent or the review queue of the organization holds its largest number of waiting requests (with scope, max_pending, pending and retry_after). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **checkEmailFirst**
> CheckEmailFirstResponse checkEmailFirst(checkEmailFirstRequest)

For applications that render their own sign-in form. Returns the sign-in methods that the organization offers, so that the form can show the next step after an address was typed. The answer does not depend on the address: `exists` is always `true`, and a known address and a new one get the same answer. Takes no credential and signs nobody in. A browser request must come from one of the allowed origins of the application named by `client_id`.

### Example

```typescript
import {
    OAuthApi,
    Configuration,
    CheckEmailFirstRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let checkEmailFirstRequest: CheckEmailFirstRequest; //

const { status, data } = await apiInstance.checkEmailFirst(
    orgId,
    checkEmailFirstRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **checkEmailFirstRequest** | **CheckEmailFirstRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**CheckEmailFirstResponse**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The organization\&#39;s sign-in methods. The same for every address. |  -  |
|**400** | &#x60;{\&quot;error\&quot;: …, \&quot;message\&quot;: …}&#x60; with error &#x60;invalid_request&#x60; or &#x60;invalid_client&#x60;. |  -  |
|**403** | &#x60;{\&quot;error\&quot;:\&quot;origin_not_allowed\&quot;}&#x60;: the page that made the request is not one of the application\&#39;s allowed origins. |  -  |
|**404** | &#x60;{\&quot;error\&quot;:\&quot;not_found\&quot;}&#x60; for an unknown organization. |  -  |
|**429** | &#x60;{\&quot;error\&quot;:\&quot;rate_limited\&quot;}&#x60;; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deviceAuthorization**
> DeviceAuthorizationResponse deviceAuthorization()

Starts the device authorization grant for a client registered for urn:ietf:params:oauth:grant-type:device_code. Public clients send client_id only; confidential clients must authenticate. The device then polls the token endpoint with the device_code. RFC 9396 authorization_details is accepted as at the authorization endpoint: types that the organization defined and the client may request; the approval page shows them, and the token carries what the person approved.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; //Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional) (default to undefined)
let clientSecret: string; //client_secret_post (optional) (default to undefined)
let clientAssertionType: string; // (optional) (default to undefined)
let clientAssertion: string; //private_key_jwt (RFC 7523) (optional) (default to undefined)
let scope: string; //Space-separated scopes. (optional) (default to undefined)
let resource: string; //RFC 8707 resource indicator (repeat the field for several): the API that the access token is for. Validated as at the authorization endpoint (absolute URI without a fragment, within the client\\\'s audience URIs; invalid_target otherwise). The access token of the device grant is issued for these resources; its token request may name a subset of them. (optional) (default to undefined)
let authorizationDetails: string; //RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). The approval page shows them; the access token carries what the person approved. (optional) (default to undefined)

const { status, data } = await apiInstance.deviceAuthorization(
    orgId,
    clientId,
    clientSecret,
    clientAssertionType,
    clientAssertion,
    scope,
    resource,
    authorizationDetails
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | (optional) defaults to undefined|
| **clientSecret** | [**string**] | client_secret_post | (optional) defaults to undefined|
| **clientAssertionType** | [**string**] |  | (optional) defaults to undefined|
| **clientAssertion** | [**string**] | private_key_jwt (RFC 7523) | (optional) defaults to undefined|
| **scope** | [**string**] | Space-separated scopes. | (optional) defaults to undefined|
| **resource** | [**string**] | RFC 8707 resource indicator (repeat the field for several): the API that the access token is for. Validated as at the authorization endpoint (absolute URI without a fragment, within the client\\\&#39;s audience URIs; invalid_target otherwise). The access token of the device grant is issued for these resources; its token request may name a subset of them. | (optional) defaults to undefined|
| **authorizationDetails** | [**string**] | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). The approval page shows them; the access token carries what the person approved. | (optional) defaults to undefined|


### Return type

**DeviceAuthorizationResponse**

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Device authorization response (RFC 8628 §3.2). |  -  |
|**400** | invalid_request (more than one client authentication method in the request), unauthorized_client (the client may not use the device grant), invalid_scope, invalid_target (a resource that is malformed or not registered for the client), or invalid_authorization_details (RFC 9396 §5: malformed, a type that the client may not request, or a field or action that the type does not allow). |  -  |
|**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. Also for a missing client_id: a public client sends its client_id, a confidential client authenticates (by HTTP Basic it needs no client_id in the body). |  * WWW-Authenticate -  <br>  |
|**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getClientConfiguration**
> RegisteredClientMetadata getClientConfiguration()

Client configuration endpoint. Authenticated with the registration_access_token issued at registration (Authorization: Bearer), presented at the same issuer the client was registered under.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.getClientConfiguration(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**RegisteredClientMetadata**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Registered client metadata (OIDC Dynamic Client Registration §4.3). Never includes client_secret or registration_access_token; optional members are omitted when empty or at their default. Sent with Cache-Control: no-store. |  -  |
|**401** | invalid_token — registration access token missing, invalid, for another client, or presented at a different issuer than the registration (WWW-Authenticate: Bearer). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getDeviceVerification**
> string getDeviceVerification()

Browser page where the end user enters the user_code (or arrives via verification_uri_complete) and approves or denies the device. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.getDeviceVerification(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**string**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | HTML page: code entry form (with inline validation errors), the device consent page, or the success / denied / error result page. |  -  |
|**302** | Redirect to the hosted login page when no user session exists; the browser returns here after sign-in. |  * Location -  <br>  |
|**429** | HTML error page — too many attempts (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getOrgSelection**
> string getOrgSelection()

Browser page shown during authorization when the signed-in user belongs to several organizations. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.getOrgSelection(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**string**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | HTML organization selector page. |  -  |
|**302** | Redirect to the hosted login page (no session) or back to /oauth/authorize once an organization is selected or none needs selecting. |  * Location -  <br>  |
|**404** | Unknown organization. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **introspect**
> IntrospectResponse introspect()

Resource servers query the active state and meta-information of an access or refresh token. Requires client (or agent) authentication. Always sent with Cache-Control: no-store.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let token: string; // (default to undefined)
let tokenTypeHint: string; // (optional) (default to undefined)
let clientId: string; //The calling client, with client_secret (client_secret_post), or an agent\\\'s id with its secret or assertion. Not needed with HTTP Basic or a client assertion. A public client cannot introspect (401 invalid_client). (optional) (default to undefined)
let clientSecret: string; //client_secret_post (optional) (default to undefined)
let clientAssertionType: string; // (optional) (default to undefined)
let clientAssertion: string; //private_key_jwt (RFC 7523) (optional) (default to undefined)

const { status, data } = await apiInstance.introspect(
    orgId,
    token,
    tokenTypeHint,
    clientId,
    clientSecret,
    clientAssertionType,
    clientAssertion
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **token** | [**string**] |  | defaults to undefined|
| **tokenTypeHint** | [**string**]**Array<&#39;access_token&#39; &#124; &#39;refresh_token&#39;>** |  | (optional) defaults to undefined|
| **clientId** | [**string**] | The calling client, with client_secret (client_secret_post), or an agent\\\&#39;s id with its secret or assertion. Not needed with HTTP Basic or a client assertion. A public client cannot introspect (401 invalid_client). | (optional) defaults to undefined|
| **clientSecret** | [**string**] | client_secret_post | (optional) defaults to undefined|
| **clientAssertionType** | [**string**] |  | (optional) defaults to undefined|
| **clientAssertion** | [**string**] | private_key_jwt (RFC 7523) | (optional) defaults to undefined|


### Return type

**IntrospectResponse**

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Introspection response (RFC 7662 §2.2). An inactive, expired, revoked or unknown token yields only {\&quot;active\&quot;: false}. For an active token the optional members are present when known: username only for a user token that carries the email scope (opaque and JWT alike); iss/aud only for tokens bound to a client; nbf/jti only for JWT access tokens; empty-string values are omitted. |  -  |
|**400** | invalid_request: token parameter missing, or more than one client authentication method in the request (RFC 6749 §2.3). |  -  |
|**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client cannot introspect. |  * WWW-Authenticate -  <br>  |
|**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **par**
> ParResponse par()

Stores the authorization request parameters server-side and returns a request_uri for the authorization endpoint. Requires client authentication; a DPoP proof binds the resulting code to the key.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let responseType: string; // (optional) (default to undefined)
let redirectUri: string; // (optional) (default to undefined)
let scope: string; // (optional) (default to undefined)
let state: string; // (optional) (default to undefined)
let nonce: string; // (optional) (default to undefined)
let codeChallenge: string; // (optional) (default to undefined)
let codeChallengeMethod: string; // (optional) (default to undefined)
let request: string; //A signed request object (JAR, RFC 9101). (optional) (default to undefined)
let resource: string; // (optional) (default to undefined)
let prompt: string; // (optional) (default to undefined)
let loginHint: string; // (optional) (default to undefined)
let authorizationDetails: string; //RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). Shown on the consent page; the grant carries what the person approved. (optional) (default to undefined)
let clientId: string; //Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional) (default to undefined)
let clientSecret: string; //client_secret_post (optional) (default to undefined)
let clientAssertionType: string; // (optional) (default to undefined)
let clientAssertion: string; //private_key_jwt (RFC 7523) (optional) (default to undefined)

const { status, data } = await apiInstance.par(
    orgId,
    responseType,
    redirectUri,
    scope,
    state,
    nonce,
    codeChallenge,
    codeChallengeMethod,
    request,
    resource,
    prompt,
    loginHint,
    authorizationDetails,
    clientId,
    clientSecret,
    clientAssertionType,
    clientAssertion
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **responseType** | [**string**] |  | (optional) defaults to undefined|
| **redirectUri** | [**string**] |  | (optional) defaults to undefined|
| **scope** | [**string**] |  | (optional) defaults to undefined|
| **state** | [**string**] |  | (optional) defaults to undefined|
| **nonce** | [**string**] |  | (optional) defaults to undefined|
| **codeChallenge** | [**string**] |  | (optional) defaults to undefined|
| **codeChallengeMethod** | [**string**] |  | (optional) defaults to undefined|
| **request** | [**string**] | A signed request object (JAR, RFC 9101). | (optional) defaults to undefined|
| **resource** | [**string**] |  | (optional) defaults to undefined|
| **prompt** | [**string**] |  | (optional) defaults to undefined|
| **loginHint** | [**string**] |  | (optional) defaults to undefined|
| **authorizationDetails** | [**string**] | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). Shown on the consent page; the grant carries what the person approved. | (optional) defaults to undefined|
| **clientId** | [**string**] | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | (optional) defaults to undefined|
| **clientSecret** | [**string**] | client_secret_post | (optional) defaults to undefined|
| **clientAssertionType** | [**string**] |  | (optional) defaults to undefined|
| **clientAssertion** | [**string**] | private_key_jwt (RFC 7523) | (optional) defaults to undefined|


### Return type

**ParResponse**

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Pushed authorization request created (RFC 9126 §2.2). |  -  |
|**400** | invalid_request (also for more than one client authentication method) / invalid_target / invalid_request_object / invalid_authorization_details (RFC 9396 §5), or the organization is unknown. |  -  |
|**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. |  * WWW-Authenticate -  <br>  |
|**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **registerClient**
> RegisterClientResponse registerClient(registerClientRequest)

Registers an OAuth client from a JSON metadata document. Authenticated with an initial access token (Authorization: Bearer) or an API key holding admin:clients:register; open registration applies when the organization allows it. Refused with invalid_client_metadata: grant_types other than authorization_code and refresh_token, response_types other than code and none, subject_type other than public, sector_identifier_uri, request_uris, userinfo_signed_response_alg, an id_token_signed_response_alg other than the organization\'s signing algorithm, and every encryption member (id_token_encrypted_response_*, userinfo_encrypted_response_*, request_object_encryption_*, authorization_encrypted_response_*).

### Example

```typescript
import {
    OAuthApi,
    Configuration,
    RegisterClientRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let registerClientRequest: RegisterClientRequest; //RFC 7591 client metadata.

const { status, data } = await apiInstance.registerClient(
    orgId,
    registerClientRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **registerClientRequest** | **RegisterClientRequest**| RFC 7591 client metadata. | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**RegisterClientResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Client registered (OIDC Dynamic Client Registration §3.2). client_secret / client_secret_expires_at only for confidential clients; registration_access_token and registration_client_uri when a registration access token was issued; the remaining optional members echo registered metadata and are omitted when empty or at their default. Sent with Cache-Control: no-store. |  -  |
|**400** | invalid_request (invalid JSON / unknown organization), invalid_client_metadata or invalid_redirect_uri. |  -  |
|**401** | invalid_token: the initial access token is missing or not valid (RFC 7591 §3, RFC 6750 §3.1). WWW-Authenticate: Bearer realm&#x3D;\&quot;Client Registration\&quot;, with error&#x3D;\&quot;invalid_token\&quot; when a token was sent. |  * WWW-Authenticate -  <br>  |
|**403** | access_denied — dynamic registration disabled for this organization, or the API key is not authorized for it. |  -  |
|**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **requestMagicLink**
> RequestMagicLinkResponse requestMagicLink(requestMagicLinkRequest)

For applications that render their own sign-in form. Mails a single-use sign-in link to the address when it belongs to an account of the organization, and gives the same answer when it does not. Signs nobody in and mints no tokens: the person opens the link, confirms on the hosted page, and is then sent to `return_to`, where the application starts its normal authorization flow. A browser request must come from one of the allowed origins of the application named by `client_id`.

### Example

```typescript
import {
    OAuthApi,
    Configuration,
    RequestMagicLinkRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let requestMagicLinkRequest: RequestMagicLinkRequest; //

const { status, data } = await apiInstance.requestMagicLink(
    orgId,
    requestMagicLinkRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **requestMagicLinkRequest** | **RequestMagicLinkRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**RequestMagicLinkResponse**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The request was accepted. The answer is the same whether or not the address belongs to an account. |  -  |
|**400** | &#x60;{\&quot;error\&quot;: …, \&quot;message\&quot;: …}&#x60; with error &#x60;invalid_request&#x60;, &#x60;invalid_client&#x60;, &#x60;invalid_return_to&#x60;, &#x60;captcha_required&#x60; or &#x60;captcha_failed&#x60;. |  -  |
|**403** | &#x60;{\&quot;error\&quot;:\&quot;origin_not_allowed\&quot;}&#x60;: the page that made the request is not one of the application\&#39;s allowed origins. |  -  |
|**404** | &#x60;{\&quot;error\&quot;:\&quot;not_found\&quot;}&#x60; for an unknown organization, &#x60;{\&quot;error\&quot;:\&quot;magic_link_disabled\&quot;}&#x60; when the organization does not offer sign-in links. |  -  |
|**429** | &#x60;{\&quot;error\&quot;:\&quot;rate_limited\&quot;}&#x60;. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **revoke**
> object revoke()

Revokes an access or refresh token (revoking a refresh token also revokes the access tokens issued with it). Requires client authentication. Always sent with Cache-Control: no-store.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let token: string; // (default to undefined)
let tokenTypeHint: string; // (optional) (default to undefined)
let clientId: string; //Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional) (default to undefined)
let clientSecret: string; //client_secret_post (optional) (default to undefined)
let clientAssertionType: string; // (optional) (default to undefined)
let clientAssertion: string; //private_key_jwt (RFC 7523) (optional) (default to undefined)

const { status, data } = await apiInstance.revoke(
    orgId,
    token,
    tokenTypeHint,
    clientId,
    clientSecret,
    clientAssertionType,
    clientAssertion
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **token** | [**string**] |  | defaults to undefined|
| **tokenTypeHint** | [**string**]**Array<&#39;access_token&#39; &#124; &#39;refresh_token&#39;>** |  | (optional) defaults to undefined|
| **clientId** | [**string**] | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | (optional) defaults to undefined|
| **clientSecret** | [**string**] | client_secret_post | (optional) defaults to undefined|
| **clientAssertionType** | [**string**] |  | (optional) defaults to undefined|
| **clientAssertion** | [**string**] | private_key_jwt (RFC 7523) | (optional) defaults to undefined|


### Return type

**object**

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The token of the calling client was revoked, or the token is unknown, expired or already revoked (RFC 7009 §2.2): 200 with an empty JSON object. |  -  |
|**400** | invalid_request (token parameter missing, or more than one client authentication method in the request, RFC 6749 §2.3), unsupported_token_type, or invalid_grant: a live token that was issued to another client or agent is not revoked (RFC 7009 §2.1). |  -  |
|**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client revokes its own tokens with its client_id. |  * WWW-Authenticate -  <br>  |
|**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **socialCallback**
> socialCallback()

Receives the provider\'s authorization response (code + state), exchanges the code, verifies the ID token / fetches the profile, finds or provisions the user and signs them in. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let provider: string; // (default to undefined)

const { status, data } = await apiInstance.socialCallback(
    orgId,
    provider
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **provider** | [**string**] |  | defaults to undefined|


### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**302** | Redirect: on success to the safe redirect target carried in the state (or the portal), to the MFA challenge when a second factor is required, to the login page with a verification notice when the signup must first be confirmed by email, or back to the hosted login page with a flash message on any failure. |  * Location -  <br>  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **socialCallbackPost**
> socialCallbackPost()

Same as GET for providers that deliver the authorization response with response_mode=form_post. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let provider: string; // (default to undefined)

const { status, data } = await apiInstance.socialCallbackPost(
    orgId,
    provider
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **provider** | [**string**] |  | defaults to undefined|


### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**302** | Redirect: on success to the safe redirect target carried in the state (or the portal), to the MFA challenge when a second factor is required, to the login page with a verification notice when the signup must first be confirmed by email, or back to the hosted login page with a flash message on any failure. |  * Location -  <br>  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **socialLogin**
> socialLogin()

Browser entry point used by the hosted login page. Generates a signed state (carrying the optional redirect_uri and client_id) and redirects to the provider\'s authorization endpoint. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let provider: string; // (default to undefined)

const { status, data } = await apiInstance.socialLogin(
    orgId,
    provider
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **provider** | [**string**] |  | defaults to undefined|


### Return type

void (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**302** | Redirect to the external provider\&#39;s authorization endpoint — or back to the hosted login page when the organization, provider or redirect target is invalid. |  * Location -  <br>  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **submitAuthorization**
> string submitAuthorization()

Same as GET; also receives the consent form submission. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.submitAuthorization(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**string**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | HTML page: the hosted login page, the consent page, the auto-submitting form for response_mode&#x3D;form_post, or an error page (unrecoverable requests are rendered as HTML errors instead of redirecting). |  -  |
|**303** | Authorization response delivered to the client\&#39;s redirect_uri in the query (default) or fragment, carrying code, state and iss (or error / error_description) — JARM modes carry a single response JWT. A session_state cookie accompanies successful responses. |  * Location -  <br>  |
|**302** | Interstitial redirect: to the hosted login page, a social identity provider, the MFA / step-up challenge, the organization selector, or to logout for prompt&#x3D;login. |  * Location -  <br>  |
|**400** | HTML error page for malformed requests (unknown client, unregistered redirect_uri, invalid request object, …). |  -  |
|**429** | too_many_requests (JSON); Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **submitDeviceVerification**
> string submitDeviceVerification()

Browser form submission: code entry, or the approve / deny decision for a device. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.submitDeviceVerification(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**string**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | HTML page: code entry form (with inline validation errors), the device consent page, or the success / denied / error result page. |  -  |
|**302** | Redirect to the hosted login page when no user session exists; the browser returns here after sign-in. |  * Location -  <br>  |
|**429** | HTML error page — too many attempts (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **submitLoginJson**
> SubmitLoginJsonResponse submitLoginJson(submitLoginJsonRequest)

Establishes the end-user browser session from JSON credentials so a following /oauth/authorize request issues a code without showing the hosted login page. Deliberately mints no tokens. Only accepted from trusted origins.

### Example

```typescript
import {
    OAuthApi,
    Configuration,
    SubmitLoginJsonRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let submitLoginJsonRequest: SubmitLoginJsonRequest; //

const { status, data } = await apiInstance.submitLoginJson(
    orgId,
    submitLoginJsonRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **submitLoginJsonRequest** | **SubmitLoginJsonRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**SubmitLoginJsonResponse**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Signed in (status&#x3D;complete — continue to /oauth/authorize) or a second factor is required (status&#x3D;mfa_required with the challenge page URL). |  -  |
|**400** | {\&quot;status\&quot;:\&quot;invalid_request\&quot;} or {\&quot;status\&quot;:\&quot;captcha_required\&quot;,\&quot;message\&quot;:…}. |  -  |
|**401** | {\&quot;status\&quot;:\&quot;invalid_credentials\&quot;}. |  -  |
|**403** | {\&quot;status\&quot;:\&quot;blocked\&quot;} or {\&quot;status\&quot;:\&quot;inactive\&quot;}; {\&quot;status\&quot;:\&quot;sso_required\&quot;,\&quot;redirect_url\&quot;:…} for an administrator of an organization that requires single sign-on for administrators. |  -  |
|**404** | {\&quot;status\&quot;:\&quot;not_found\&quot;} — unknown or inactive organization. |  -  |
|**429** | {\&quot;status\&quot;:\&quot;rate_limited\&quot;}; with a message when the limit of CAPTCHA checks was reached. |  -  |
|**503** | {\&quot;status\&quot;:\&quot;captcha_unavailable\&quot;,\&quot;message\&quot;:…}: the CAPTCHA provider could not be reached and the organization blocks sign-in then. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **submitOrgSelection**
> string submitOrgSelection()

Stores the chosen organization in the session and resumes the pending authorization request. Not a JSON API.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.submitOrgSelection(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**string**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | HTML organization selector page. |  -  |
|**302** | Redirect to the hosted login page (no session) or back to /oauth/authorize once an organization is selected or none needs selecting. |  * Location -  <br>  |
|**404** | Unknown organization. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **token**
> TokenResponse token()

Issues tokens for authorization_code, refresh_token, client_credentials, urn:ietf:params:oauth:grant-type:token-exchange (RFC 8693, with the ID-JAG, Txn-Token and Workload Authorization Grant profiles), urn:ietf:params:oauth:grant-type:jwt-bearer (RFC 7523: ID-JAG redemption by an authenticated client, or a Workload Authorization Grant of a registered workload identity provider, which needs no client authentication), urn:openid:params:grant-type:ciba and urn:ietf:params:oauth:grant-type:device_code. An agent that started a CIBA request with its own credential sends that credential as the bearer token when it collects the answer, with no client authentication. Accepts application/x-www-form-urlencoded or JSON bodies.

### Example

```typescript
import {
    OAuthApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new OAuthApi(configuration);

let orgId: string; // (default to undefined)
let grantType: string; // (default to undefined)
let code: string; // (optional) (default to undefined)
let redirectUri: string; // (optional) (default to undefined)
let codeVerifier: string; // (optional) (default to undefined)
let refreshToken: string; // (optional) (default to undefined)
let deviceCode: string; // (optional) (default to undefined)
let authReqId: string; //CIBA: the auth_req_id that the backchannel authentication endpoint returned. (optional) (default to undefined)
let scope: string; // (optional) (default to undefined)
let resource: string; //RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists. (optional) (default to undefined)
let authorizationDetails: string; //RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details. (optional) (default to undefined)
let subjectToken: string; //Token exchange (RFC 8693) (optional) (default to undefined)
let subjectTokenType: string; // (optional) (default to undefined)
let actorToken: string; // (optional) (default to undefined)
let actorTokenType: string; // (optional) (default to undefined)
let requestedTokenType: string; //Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience. (optional) (default to undefined)
let audience: string; //Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for. (optional) (default to undefined)
let assertion: string; //JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt) (optional) (default to undefined)
let clientId: string; //Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional) (default to undefined)
let clientSecret: string; //client_secret_post (optional) (default to undefined)
let clientAssertionType: string; // (optional) (default to undefined)
let clientAssertion: string; //private_key_jwt (RFC 7523) (optional) (default to undefined)

const { status, data } = await apiInstance.token(
    orgId,
    grantType,
    code,
    redirectUri,
    codeVerifier,
    refreshToken,
    deviceCode,
    authReqId,
    scope,
    resource,
    authorizationDetails,
    subjectToken,
    subjectTokenType,
    actorToken,
    actorTokenType,
    requestedTokenType,
    audience,
    assertion,
    clientId,
    clientSecret,
    clientAssertionType,
    clientAssertion
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **grantType** | [**string**] |  | defaults to undefined|
| **code** | [**string**] |  | (optional) defaults to undefined|
| **redirectUri** | [**string**] |  | (optional) defaults to undefined|
| **codeVerifier** | [**string**] |  | (optional) defaults to undefined|
| **refreshToken** | [**string**] |  | (optional) defaults to undefined|
| **deviceCode** | [**string**] |  | (optional) defaults to undefined|
| **authReqId** | [**string**] | CIBA: the auth_req_id that the backchannel authentication endpoint returned. | (optional) defaults to undefined|
| **scope** | [**string**] |  | (optional) defaults to undefined|
| **resource** | [**string**] | RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists. | (optional) defaults to undefined|
| **authorizationDetails** | [**string**] | RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details. | (optional) defaults to undefined|
| **subjectToken** | [**string**] | Token exchange (RFC 8693) | (optional) defaults to undefined|
| **subjectTokenType** | [**string**] |  | (optional) defaults to undefined|
| **actorToken** | [**string**] |  | (optional) defaults to undefined|
| **actorTokenType** | [**string**] |  | (optional) defaults to undefined|
| **requestedTokenType** | [**string**] | Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience. | (optional) defaults to undefined|
| **audience** | [**string**] | Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for. | (optional) defaults to undefined|
| **assertion** | [**string**] | JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt) | (optional) defaults to undefined|
| **clientId** | [**string**] | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | (optional) defaults to undefined|
| **clientSecret** | [**string**] | client_secret_post | (optional) defaults to undefined|
| **clientAssertionType** | [**string**] |  | (optional) defaults to undefined|
| **clientAssertion** | [**string**] | private_key_jwt (RFC 7523) | (optional) defaults to undefined|


### Return type

**TokenResponse**

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Token response (RFC 6749 §5.1). Which optional members are present depends on the grant: refresh_token only when the client may use the refresh_token grant; id_token for authorization_code / CIBA / device grants with the openid scope; issued_token_type for token exchange (including ID-JAG and Txn-Token, whose token_type is N_A and which carry no scope unless scopes were granted); authorization_details (RFC 9396 §7) when the access token carries authorization details (a user grant that the person approved with them, or agent-initiated CIBA); jit_request_id and task_id only for agent-initiated CIBA. Always sent with Cache-Control: no-store. |  * DPoP-Nonce - Fresh server nonce when the request carried a DPoP proof (RFC 9449 §8). <br>  |
|**400** | invalid_request (also for more than one client authentication method) / invalid_grant / unauthorized_client (the client may not use this grant) / unsupported_grant_type / invalid_scope / invalid_target / invalid_authorization_details (RFC 9396: malformed, or not within the grant) / access_denied (an agent refused by a conditional access policy or not allowed to act for users; a user who denied a device or CIBA request): every token endpoint error but invalid_client is 400 (RFC 6749 §5.2). |  -  |
|**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client authenticates by sending its client_id. |  * WWW-Authenticate -  <br>  |
|**403** | plan_limit_reached (a LumoAuth extension): the month\&#39;s included machine-to-machine tokens or active agents are used on a plan without overage; error_description says which. |  -  |
|**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

