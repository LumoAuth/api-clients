# OAuthApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**authorize**](OAuthApi.md#authorize) | **GET** /orgs/{orgId}/api/v1/oauth/authorize | OAuth 2.1 / OIDC authorization endpoint |
| [**backchannelAuthorize**](OAuthApi.md#backchannelAuthorize) | **POST** /orgs/{orgId}/api/v1/oauth/bc-authorize | CIBA backchannel authentication request |
| [**checkEmailFirst**](OAuthApi.md#checkEmailFirst) | **POST** /orgs/{orgId}/api/v1/oauth/check-email | Sign-in methods for an email-first form |
| [**deviceAuthorization**](OAuthApi.md#deviceAuthorization) | **POST** /orgs/{orgId}/api/v1/oauth/device_authorization | Device authorization request (RFC 8628) |
| [**getClientConfiguration**](OAuthApi.md#getClientConfiguration) | **GET** /orgs/{orgId}/api/v1/connect/register/{clientId} | Read a dynamically registered client (RFC 7592 / OIDC DCR §4) |
| [**getDeviceVerification**](OAuthApi.md#getDeviceVerification) | **GET** /orgs/{orgId}/api/v1/oauth/device | Device verification page (RFC 8628 §3.3) |
| [**getOrgSelection**](OAuthApi.md#getOrgSelection) | **GET** /orgs/{orgId}/api/v1/oauth/org-select | Organization selector page |
| [**introspect**](OAuthApi.md#introspect) | **POST** /orgs/{orgId}/api/v1/oauth/introspect | Token introspection (RFC 7662) |
| [**par**](OAuthApi.md#par) | **POST** /orgs/{orgId}/api/v1/oauth/par | Pushed authorization request (RFC 9126) |
| [**registerClient**](OAuthApi.md#registerClient) | **POST** /orgs/{orgId}/api/v1/connect/register | Dynamic client registration (RFC 7591 / OIDC DCR) |
| [**requestMagicLink**](OAuthApi.md#requestMagicLink) | **POST** /orgs/{orgId}/api/v1/oauth/magic-link | Request a sign-in link by email |
| [**revoke**](OAuthApi.md#revoke) | **POST** /orgs/{orgId}/api/v1/oauth/revoke | Token revocation (RFC 7009) |
| [**socialCallback**](OAuthApi.md#socialCallback) | **GET** /orgs/{orgId}/api/v1/oauth/social/{provider}/callback | Social / enterprise identity-provider callback |
| [**socialCallbackPost**](OAuthApi.md#socialCallbackPost) | **POST** /orgs/{orgId}/api/v1/oauth/social/{provider}/callback | Social / enterprise identity-provider callback (form_post) |
| [**socialLogin**](OAuthApi.md#socialLogin) | **GET** /orgs/{orgId}/api/v1/oauth/social/{provider} | Start social / enterprise identity-provider login |
| [**submitAuthorization**](OAuthApi.md#submitAuthorization) | **POST** /orgs/{orgId}/api/v1/oauth/authorize | OAuth 2.1 / OIDC authorization endpoint (form submission) |
| [**submitDeviceVerification**](OAuthApi.md#submitDeviceVerification) | **POST** /orgs/{orgId}/api/v1/oauth/device | Submit device verification |
| [**submitLoginJson**](OAuthApi.md#submitLoginJson) | **POST** /orgs/{orgId}/api/v1/oauth/login/json | Programmatic (JSON) login for the authorization flow |
| [**submitOrgSelection**](OAuthApi.md#submitOrgSelection) | **POST** /orgs/{orgId}/api/v1/oauth/org-select | Submit organization selection |
| [**token**](OAuthApi.md#token) | **POST** /orgs/{orgId}/api/v1/oauth/token | OAuth 2.1 token endpoint |


<a id="authorize"></a>
# **authorize**
> String authorize(orgId)

OAuth 2.1 / OIDC authorization endpoint

Browser-facing: validates the authorization request (query parameters, request object or PAR request_uri), renders the hosted login / consent pages and finally delivers the authorization response (code, state, iss, session_state — or a JARM JWT) to the client&#39;s redirect_uri in the requested response_mode. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      String result = apiInstance.authorize(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#authorize");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | HTML page: the hosted login page, the consent page, the auto-submitting form for response_mode&#x3D;form_post, or an error page (unrecoverable requests are rendered as HTML errors instead of redirecting). |  -  |
| **303** | Authorization response delivered to the client&#39;s redirect_uri in the query (default) or fragment, carrying code, state and iss (or error / error_description) — JARM modes carry a single response JWT. A session_state cookie accompanies successful responses. |  * Location -  <br>  |
| **302** | Interstitial redirect: to the hosted login page, a social identity provider, the MFA / step-up challenge, the organization selector, or to logout for prompt&#x3D;login. |  * Location -  <br>  |
| **400** | HTML error page for malformed requests (unknown client, unregistered redirect_uri, invalid request object, …). |  -  |
| **429** | too_many_requests (JSON); Retry-After names the seconds to wait. |  -  |

<a id="backchannelAuthorize"></a>
# **backchannelAuthorize**
> BackchannelAuthorizeResponse backchannelAuthorize(orgId, scope, loginHint, loginHintToken, idTokenHint, bindingMessage, acrValues, requestedExpiry, clientNotificationToken, authorizationDetails, clientId, clientSecret, clientAssertionType, clientAssertion)

CIBA backchannel authentication request

OpenID Connect Client-Initiated Backchannel Authentication (CIBA Core §7). Classic CIBA: an authenticated client identifies the end user with login_hint / id_token_hint / login_hint_token. Agent-initiated CIBA: an agent (Authorization: Bearer with its agent credential, optionally on behalf of a CIBA-enabled client via agent_id) asks a user to approve RFC 9396 authorization_details. Poll the token endpoint with grant_type&#x3D;urn:openid:params:grant-type:ciba and the returned auth_req_id.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure HTTP basic authorization: ClientAuth
    HttpBasicAuth ClientAuth = (HttpBasicAuth) defaultClient.getAuthentication("ClientAuth");
    ClientAuth.setUsername("YOUR USERNAME");
    ClientAuth.setPassword("YOUR PASSWORD");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String scope = "scope_example"; // String | 
    String loginHint = "loginHint_example"; // String | 
    String loginHintToken = "loginHintToken_example"; // String | 
    String idTokenHint = "idTokenHint_example"; // String | 
    String bindingMessage = "bindingMessage_example"; // String | 
    String acrValues = "acrValues_example"; // String | 
    Integer requestedExpiry = 56; // Integer | Seconds. An application's request: only shortens the lifetime, which is 120 s; at least 30. An agent-initiated request: 30 to 600, default 300. A value outside the range is moved into it, not refused.
    String clientNotificationToken = "clientNotificationToken_example"; // String | 
    String authorizationDetails = "authorizationDetails_example"; // String | 
    String clientId = "clientId_example"; // String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
    String clientSecret = "clientSecret_example"; // String | client_secret_post
    String clientAssertionType = "clientAssertionType_example"; // String | 
    String clientAssertion = "clientAssertion_example"; // String | private_key_jwt (RFC 7523)
    try {
      BackchannelAuthorizeResponse result = apiInstance.backchannelAuthorize(orgId, scope, loginHint, loginHintToken, idTokenHint, bindingMessage, acrValues, requestedExpiry, clientNotificationToken, authorizationDetails, clientId, clientSecret, clientAssertionType, clientAssertion);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#backchannelAuthorize");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **scope** | **String**|  | |
| **loginHint** | **String**|  | [optional] |
| **loginHintToken** | **String**|  | [optional] |
| **idTokenHint** | **String**|  | [optional] |
| **bindingMessage** | **String**|  | [optional] |
| **acrValues** | **String**|  | [optional] |
| **requestedExpiry** | **Integer**| Seconds. An application&#39;s request: only shortens the lifetime, which is 120 s; at least 30. An agent-initiated request: 30 to 600, default 300. A value outside the range is moved into it, not refused. | [optional] |
| **clientNotificationToken** | **String**|  | [optional] |
| **authorizationDetails** | **String**|  | [optional] |
| **clientId** | **String**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **clientSecret** | **String**| client_secret_post | [optional] |
| **clientAssertionType** | **String**|  | [optional] |
| **clientAssertion** | **String**| private_key_jwt (RFC 7523) | [optional] |

### Return type

[**BackchannelAuthorizeResponse**](BackchannelAuthorizeResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Authentication request accepted (CIBA Core §7.3). The hint is never confirmed: an unknown user yields an unstored auth_req_id of the same shape. interval is present for poll and ping delivery modes (always for agent-initiated requests). |  -  |
| **400** | invalid_request (also for more than one client authentication method; an agent&#39;s Bearer / DPoP credential next to the application&#39;s credentials is not a second one), unauthorized_client (CIBA not enabled for the client or plan, or agent_id named but not authenticated by that agent), invalid_scope, missing_user_code / invalid_user_code or invalid_authorization_details (CIBA Core §13). |  -  |
| **401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. |  * WWW-Authenticate -  <br>  |
| **403** | access_denied. Agent profile: the organization switched agent-initiated requests off, the agent may not act on behalf of users, the plan has no just-in-time agent permissions (with feature and upgrade), or an authorization policy denies the request for this agent. plan_limit_reached (with limit, included and current): the plan&#39;s monthly number of agent requests that wait for a person is used. Each of these is decided before the user is looked up, so the answer is the same for every hint. A refusal that depends on the user (an inactive account, a user outside the audience of the agent) is never an error: it is answered with 200 like an unknown user, and the reason is in the audit log. |  -  |
| **429** | too_many_requests (rate limit exceeded; Retry-After names the seconds to wait), or slow_down when the target user already has too many pending requests. Agent profile: limit_exceeded when a limit rule refuses the request (with limit and retry_after), and too_many_pending_approvals when the agent or the review queue of the organization holds its largest number of waiting requests (with scope, max_pending, pending and retry_after). |  -  |

<a id="checkEmailFirst"></a>
# **checkEmailFirst**
> CheckEmailFirstResponse checkEmailFirst(orgId, checkEmailFirstRequest)

Sign-in methods for an email-first form

For applications that render their own sign-in form. Returns the sign-in methods that the organization offers, so that the form can show the next step after an address was typed. The answer does not depend on the address: &#x60;exists&#x60; is always &#x60;true&#x60;, and a known address and a new one get the same answer. Takes no credential and signs nobody in. A browser request must come from one of the allowed origins of the application named by &#x60;client_id&#x60;.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    CheckEmailFirstRequest checkEmailFirstRequest = new CheckEmailFirstRequest(); // CheckEmailFirstRequest | 
    try {
      CheckEmailFirstResponse result = apiInstance.checkEmailFirst(orgId, checkEmailFirstRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#checkEmailFirst");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **checkEmailFirstRequest** | [**CheckEmailFirstRequest**](CheckEmailFirstRequest.md)|  | |

### Return type

[**CheckEmailFirstResponse**](CheckEmailFirstResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The organization&#39;s sign-in methods. The same for every address. |  -  |
| **400** | &#x60;{\&quot;error\&quot;: …, \&quot;message\&quot;: …}&#x60; with error &#x60;invalid_request&#x60; or &#x60;invalid_client&#x60;. |  -  |
| **403** | &#x60;{\&quot;error\&quot;:\&quot;origin_not_allowed\&quot;}&#x60;: the page that made the request is not one of the application&#39;s allowed origins. |  -  |
| **404** | &#x60;{\&quot;error\&quot;:\&quot;not_found\&quot;}&#x60; for an unknown organization. |  -  |
| **429** | &#x60;{\&quot;error\&quot;:\&quot;rate_limited\&quot;}&#x60;; Retry-After names the seconds to wait. |  -  |

<a id="deviceAuthorization"></a>
# **deviceAuthorization**
> DeviceAuthorizationResponse deviceAuthorization(orgId, clientId, clientSecret, clientAssertionType, clientAssertion, scope, resource, authorizationDetails)

Device authorization request (RFC 8628)

Starts the device authorization grant for a client registered for urn:ietf:params:oauth:grant-type:device_code. Public clients send client_id only; confidential clients must authenticate. The device then polls the token endpoint with the device_code. RFC 9396 authorization_details is accepted as at the authorization endpoint: types that the organization defined and the client may request; the approval page shows them, and the token carries what the person approved.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure HTTP basic authorization: ClientAuth
    HttpBasicAuth ClientAuth = (HttpBasicAuth) defaultClient.getAuthentication("ClientAuth");
    ClientAuth.setUsername("YOUR USERNAME");
    ClientAuth.setPassword("YOUR PASSWORD");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String clientId = "clientId_example"; // String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
    String clientSecret = "clientSecret_example"; // String | client_secret_post
    String clientAssertionType = "clientAssertionType_example"; // String | 
    String clientAssertion = "clientAssertion_example"; // String | private_key_jwt (RFC 7523)
    String scope = "scope_example"; // String | Space-separated scopes.
    URI resource = new URI(); // URI | RFC 8707 resource indicator (repeat the field for several): the API that the access token is for. Validated as at the authorization endpoint (absolute URI without a fragment, within the client's audience URIs; invalid_target otherwise). The access token of the device grant is issued for these resources; its token request may name a subset of them.
    String authorizationDetails = "authorizationDetails_example"; // String | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). The approval page shows them; the access token carries what the person approved.
    try {
      DeviceAuthorizationResponse result = apiInstance.deviceAuthorization(orgId, clientId, clientSecret, clientAssertionType, clientAssertion, scope, resource, authorizationDetails);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#deviceAuthorization");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **clientId** | **String**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **clientSecret** | **String**| client_secret_post | [optional] |
| **clientAssertionType** | **String**|  | [optional] |
| **clientAssertion** | **String**| private_key_jwt (RFC 7523) | [optional] |
| **scope** | **String**| Space-separated scopes. | [optional] |
| **resource** | **URI**| RFC 8707 resource indicator (repeat the field for several): the API that the access token is for. Validated as at the authorization endpoint (absolute URI without a fragment, within the client&#39;s audience URIs; invalid_target otherwise). The access token of the device grant is issued for these resources; its token request may name a subset of them. | [optional] |
| **authorizationDetails** | **String**| RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). The approval page shows them; the access token carries what the person approved. | [optional] |

### Return type

[**DeviceAuthorizationResponse**](DeviceAuthorizationResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Device authorization response (RFC 8628 §3.2). |  -  |
| **400** | invalid_request (more than one client authentication method in the request), unauthorized_client (the client may not use the device grant), invalid_scope, invalid_target (a resource that is malformed or not registered for the client), or invalid_authorization_details (RFC 9396 §5: malformed, a type that the client may not request, or a field or action that the type does not allow). |  -  |
| **401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. Also for a missing client_id: a public client sends its client_id, a confidential client authenticates (by HTTP Basic it needs no client_id in the body). |  * WWW-Authenticate -  <br>  |
| **429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

<a id="getClientConfiguration"></a>
# **getClientConfiguration**
> RegisteredClientMetadata getClientConfiguration(orgId, clientId)

Read a dynamically registered client (RFC 7592 / OIDC DCR §4)

Client configuration endpoint. Authenticated with the registration_access_token issued at registration (Authorization: Bearer), presented at the same issuer the client was registered under.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String clientId = "clientId_example"; // String | 
    try {
      RegisteredClientMetadata result = apiInstance.getClientConfiguration(orgId, clientId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#getClientConfiguration");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **clientId** | **String**|  | |

### Return type

[**RegisteredClientMetadata**](RegisteredClientMetadata.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Registered client metadata (OIDC Dynamic Client Registration §4.3). Never includes client_secret or registration_access_token; optional members are omitted when empty or at their default. Sent with Cache-Control: no-store. |  -  |
| **401** | invalid_token — registration access token missing, invalid, for another client, or presented at a different issuer than the registration (WWW-Authenticate: Bearer). |  -  |

<a id="getDeviceVerification"></a>
# **getDeviceVerification**
> String getDeviceVerification(orgId)

Device verification page (RFC 8628 §3.3)

Browser page where the end user enters the user_code (or arrives via verification_uri_complete) and approves or denies the device. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      String result = apiInstance.getDeviceVerification(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#getDeviceVerification");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | HTML page: code entry form (with inline validation errors), the device consent page, or the success / denied / error result page. |  -  |
| **302** | Redirect to the hosted login page when no user session exists; the browser returns here after sign-in. |  * Location -  <br>  |
| **429** | HTML error page — too many attempts (Retry-After header). |  -  |

<a id="getOrgSelection"></a>
# **getOrgSelection**
> String getOrgSelection(orgId)

Organization selector page

Browser page shown during authorization when the signed-in user belongs to several organizations. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      String result = apiInstance.getOrgSelection(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#getOrgSelection");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | HTML organization selector page. |  -  |
| **302** | Redirect to the hosted login page (no session) or back to /oauth/authorize once an organization is selected or none needs selecting. |  * Location -  <br>  |
| **404** | Unknown organization. |  -  |

<a id="introspect"></a>
# **introspect**
> IntrospectResponse introspect(orgId, token, tokenTypeHint, clientId, clientSecret, clientAssertionType, clientAssertion)

Token introspection (RFC 7662)

Resource servers query the active state and meta-information of an access or refresh token. Requires client (or agent) authentication. Always sent with Cache-Control: no-store.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure HTTP basic authorization: ClientAuth
    HttpBasicAuth ClientAuth = (HttpBasicAuth) defaultClient.getAuthentication("ClientAuth");
    ClientAuth.setUsername("YOUR USERNAME");
    ClientAuth.setPassword("YOUR PASSWORD");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String token = "token_example"; // String | 
    String tokenTypeHint = "access_token"; // String | 
    String clientId = "clientId_example"; // String | The calling client, with client_secret (client_secret_post), or an agent's id with its secret or assertion. Not needed with HTTP Basic or a client assertion. A public client cannot introspect (401 invalid_client).
    String clientSecret = "clientSecret_example"; // String | client_secret_post
    String clientAssertionType = "clientAssertionType_example"; // String | 
    String clientAssertion = "clientAssertion_example"; // String | private_key_jwt (RFC 7523)
    try {
      IntrospectResponse result = apiInstance.introspect(orgId, token, tokenTypeHint, clientId, clientSecret, clientAssertionType, clientAssertion);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#introspect");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **token** | **String**|  | |
| **tokenTypeHint** | **String**|  | [optional] [enum: access_token, refresh_token] |
| **clientId** | **String**| The calling client, with client_secret (client_secret_post), or an agent&#39;s id with its secret or assertion. Not needed with HTTP Basic or a client assertion. A public client cannot introspect (401 invalid_client). | [optional] |
| **clientSecret** | **String**| client_secret_post | [optional] |
| **clientAssertionType** | **String**|  | [optional] |
| **clientAssertion** | **String**| private_key_jwt (RFC 7523) | [optional] |

### Return type

[**IntrospectResponse**](IntrospectResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Introspection response (RFC 7662 §2.2). An inactive, expired, revoked or unknown token yields only {\&quot;active\&quot;: false}. For an active token the optional members are present when known: username only for a user token that carries the email scope (opaque and JWT alike); iss/aud only for tokens bound to a client; nbf/jti only for JWT access tokens; empty-string values are omitted. |  -  |
| **400** | invalid_request: token parameter missing, or more than one client authentication method in the request (RFC 6749 §2.3). |  -  |
| **401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client cannot introspect. |  * WWW-Authenticate -  <br>  |
| **429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

<a id="par"></a>
# **par**
> ParResponse par(orgId, responseType, redirectUri, scope, state, nonce, codeChallenge, codeChallengeMethod, request, resource, prompt, loginHint, authorizationDetails, clientId, clientSecret, clientAssertionType, clientAssertion)

Pushed authorization request (RFC 9126)

Stores the authorization request parameters server-side and returns a request_uri for the authorization endpoint. Requires client authentication; a DPoP proof binds the resulting code to the key.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure HTTP basic authorization: ClientAuth
    HttpBasicAuth ClientAuth = (HttpBasicAuth) defaultClient.getAuthentication("ClientAuth");
    ClientAuth.setUsername("YOUR USERNAME");
    ClientAuth.setPassword("YOUR PASSWORD");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String responseType = "responseType_example"; // String | 
    URI redirectUri = new URI(); // URI | 
    String scope = "scope_example"; // String | 
    String state = "state_example"; // String | 
    String nonce = "nonce_example"; // String | 
    String codeChallenge = "codeChallenge_example"; // String | 
    String codeChallengeMethod = "codeChallengeMethod_example"; // String | 
    String request = "request_example"; // String | A signed request object (JAR, RFC 9101).
    URI resource = new URI(); // URI | 
    String prompt = "prompt_example"; // String | 
    String loginHint = "loginHint_example"; // String | 
    String authorizationDetails = "authorizationDetails_example"; // String | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). Shown on the consent page; the grant carries what the person approved.
    String clientId = "clientId_example"; // String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
    String clientSecret = "clientSecret_example"; // String | client_secret_post
    String clientAssertionType = "clientAssertionType_example"; // String | 
    String clientAssertion = "clientAssertion_example"; // String | private_key_jwt (RFC 7523)
    try {
      ParResponse result = apiInstance.par(orgId, responseType, redirectUri, scope, state, nonce, codeChallenge, codeChallengeMethod, request, resource, prompt, loginHint, authorizationDetails, clientId, clientSecret, clientAssertionType, clientAssertion);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#par");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **responseType** | **String**|  | [optional] |
| **redirectUri** | **URI**|  | [optional] |
| **scope** | **String**|  | [optional] |
| **state** | **String**|  | [optional] |
| **nonce** | **String**|  | [optional] |
| **codeChallenge** | **String**|  | [optional] |
| **codeChallengeMethod** | **String**|  | [optional] |
| **request** | **String**| A signed request object (JAR, RFC 9101). | [optional] |
| **resource** | **URI**|  | [optional] |
| **prompt** | **String**|  | [optional] |
| **loginHint** | **String**|  | [optional] |
| **authorizationDetails** | **String**| RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). Shown on the consent page; the grant carries what the person approved. | [optional] |
| **clientId** | **String**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **clientSecret** | **String**| client_secret_post | [optional] |
| **clientAssertionType** | **String**|  | [optional] |
| **clientAssertion** | **String**| private_key_jwt (RFC 7523) | [optional] |

### Return type

[**ParResponse**](ParResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | Pushed authorization request created (RFC 9126 §2.2). |  -  |
| **400** | invalid_request (also for more than one client authentication method) / invalid_target / invalid_request_object / invalid_authorization_details (RFC 9396 §5), or the organization is unknown. |  -  |
| **401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. |  * WWW-Authenticate -  <br>  |
| **429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

<a id="registerClient"></a>
# **registerClient**
> RegisterClientResponse registerClient(orgId, registerClientRequest)

Dynamic client registration (RFC 7591 / OIDC DCR)

Registers an OAuth client from a JSON metadata document. Authenticated with an initial access token (Authorization: Bearer) or an API key holding admin:clients:register; open registration applies when the organization allows it. Refused with invalid_client_metadata: grant_types other than authorization_code and refresh_token, response_types other than code and none, subject_type other than public, sector_identifier_uri, request_uris, userinfo_signed_response_alg, an id_token_signed_response_alg other than the organization&#39;s signing algorithm, and every encryption member (id_token_encrypted_response_*, userinfo_encrypted_response_*, request_object_encryption_*, authorization_encrypted_response_*).

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    RegisterClientRequest registerClientRequest = new RegisterClientRequest(); // RegisterClientRequest | RFC 7591 client metadata.
    try {
      RegisterClientResponse result = apiInstance.registerClient(orgId, registerClientRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#registerClient");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **registerClientRequest** | [**RegisterClientRequest**](RegisterClientRequest.md)| RFC 7591 client metadata. | |

### Return type

[**RegisterClientResponse**](RegisterClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | Client registered (OIDC Dynamic Client Registration §3.2). client_secret / client_secret_expires_at only for confidential clients; registration_access_token and registration_client_uri when a registration access token was issued; the remaining optional members echo registered metadata and are omitted when empty or at their default. Sent with Cache-Control: no-store. |  -  |
| **400** | invalid_request (invalid JSON / unknown organization), invalid_client_metadata or invalid_redirect_uri. |  -  |
| **401** | invalid_token: the initial access token is missing or not valid (RFC 7591 §3, RFC 6750 §3.1). WWW-Authenticate: Bearer realm&#x3D;\&quot;Client Registration\&quot;, with error&#x3D;\&quot;invalid_token\&quot; when a token was sent. |  * WWW-Authenticate -  <br>  |
| **403** | access_denied — dynamic registration disabled for this organization, or the API key is not authorized for it. |  -  |
| **429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

<a id="requestMagicLink"></a>
# **requestMagicLink**
> RequestMagicLinkResponse requestMagicLink(orgId, requestMagicLinkRequest)

Request a sign-in link by email

For applications that render their own sign-in form. Mails a single-use sign-in link to the address when it belongs to an account of the organization, and gives the same answer when it does not. Signs nobody in and mints no tokens: the person opens the link, confirms on the hosted page, and is then sent to &#x60;return_to&#x60;, where the application starts its normal authorization flow. A browser request must come from one of the allowed origins of the application named by &#x60;client_id&#x60;.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    RequestMagicLinkRequest requestMagicLinkRequest = new RequestMagicLinkRequest(); // RequestMagicLinkRequest | 
    try {
      RequestMagicLinkResponse result = apiInstance.requestMagicLink(orgId, requestMagicLinkRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#requestMagicLink");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **requestMagicLinkRequest** | [**RequestMagicLinkRequest**](RequestMagicLinkRequest.md)|  | |

### Return type

[**RequestMagicLinkResponse**](RequestMagicLinkResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The request was accepted. The answer is the same whether or not the address belongs to an account. |  -  |
| **400** | &#x60;{\&quot;error\&quot;: …, \&quot;message\&quot;: …}&#x60; with error &#x60;invalid_request&#x60;, &#x60;invalid_client&#x60;, &#x60;invalid_return_to&#x60;, &#x60;captcha_required&#x60; or &#x60;captcha_failed&#x60;. |  -  |
| **403** | &#x60;{\&quot;error\&quot;:\&quot;origin_not_allowed\&quot;}&#x60;: the page that made the request is not one of the application&#39;s allowed origins. |  -  |
| **404** | &#x60;{\&quot;error\&quot;:\&quot;not_found\&quot;}&#x60; for an unknown organization, &#x60;{\&quot;error\&quot;:\&quot;magic_link_disabled\&quot;}&#x60; when the organization does not offer sign-in links. |  -  |
| **429** | &#x60;{\&quot;error\&quot;:\&quot;rate_limited\&quot;}&#x60;. |  -  |

<a id="revoke"></a>
# **revoke**
> Object revoke(orgId, token, tokenTypeHint, clientId, clientSecret, clientAssertionType, clientAssertion)

Token revocation (RFC 7009)

Revokes an access or refresh token (revoking a refresh token also revokes the access tokens issued with it). Requires client authentication. Always sent with Cache-Control: no-store.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure HTTP basic authorization: ClientAuth
    HttpBasicAuth ClientAuth = (HttpBasicAuth) defaultClient.getAuthentication("ClientAuth");
    ClientAuth.setUsername("YOUR USERNAME");
    ClientAuth.setPassword("YOUR PASSWORD");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String token = "token_example"; // String | 
    String tokenTypeHint = "access_token"; // String | 
    String clientId = "clientId_example"; // String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
    String clientSecret = "clientSecret_example"; // String | client_secret_post
    String clientAssertionType = "clientAssertionType_example"; // String | 
    String clientAssertion = "clientAssertion_example"; // String | private_key_jwt (RFC 7523)
    try {
      Object result = apiInstance.revoke(orgId, token, tokenTypeHint, clientId, clientSecret, clientAssertionType, clientAssertion);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#revoke");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **token** | **String**|  | |
| **tokenTypeHint** | **String**|  | [optional] [enum: access_token, refresh_token] |
| **clientId** | **String**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **clientSecret** | **String**| client_secret_post | [optional] |
| **clientAssertionType** | **String**|  | [optional] |
| **clientAssertion** | **String**| private_key_jwt (RFC 7523) | [optional] |

### Return type

**Object**

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The token of the calling client was revoked, or the token is unknown, expired or already revoked (RFC 7009 §2.2): 200 with an empty JSON object. |  -  |
| **400** | invalid_request (token parameter missing, or more than one client authentication method in the request, RFC 6749 §2.3), unsupported_token_type, or invalid_grant: a live token that was issued to another client or agent is not revoked (RFC 7009 §2.1). |  -  |
| **401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client revokes its own tokens with its client_id. |  * WWW-Authenticate -  <br>  |
| **429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

<a id="socialCallback"></a>
# **socialCallback**
> socialCallback(orgId, provider)

Social / enterprise identity-provider callback

Receives the provider&#39;s authorization response (code + state), exchanges the code, verifies the ID token / fetches the profile, finds or provisions the user and signs them in. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String provider = "provider_example"; // String | 
    try {
      apiInstance.socialCallback(orgId, provider);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#socialCallback");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **provider** | **String**|  | |

### Return type

null (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **302** | Redirect: on success to the safe redirect target carried in the state (or the portal), to the MFA challenge when a second factor is required, to the login page with a verification notice when the signup must first be confirmed by email, or back to the hosted login page with a flash message on any failure. |  * Location -  <br>  |

<a id="socialCallbackPost"></a>
# **socialCallbackPost**
> socialCallbackPost(orgId, provider)

Social / enterprise identity-provider callback (form_post)

Same as GET for providers that deliver the authorization response with response_mode&#x3D;form_post. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String provider = "provider_example"; // String | 
    try {
      apiInstance.socialCallbackPost(orgId, provider);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#socialCallbackPost");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **provider** | **String**|  | |

### Return type

null (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **302** | Redirect: on success to the safe redirect target carried in the state (or the portal), to the MFA challenge when a second factor is required, to the login page with a verification notice when the signup must first be confirmed by email, or back to the hosted login page with a flash message on any failure. |  * Location -  <br>  |

<a id="socialLogin"></a>
# **socialLogin**
> socialLogin(orgId, provider)

Start social / enterprise identity-provider login

Browser entry point used by the hosted login page. Generates a signed state (carrying the optional redirect_uri and client_id) and redirects to the provider&#39;s authorization endpoint. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String provider = "provider_example"; // String | 
    try {
      apiInstance.socialLogin(orgId, provider);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#socialLogin");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **provider** | **String**|  | |

### Return type

null (empty response body)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: Not defined

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **302** | Redirect to the external provider&#39;s authorization endpoint — or back to the hosted login page when the organization, provider or redirect target is invalid. |  * Location -  <br>  |

<a id="submitAuthorization"></a>
# **submitAuthorization**
> String submitAuthorization(orgId)

OAuth 2.1 / OIDC authorization endpoint (form submission)

Same as GET; also receives the consent form submission. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      String result = apiInstance.submitAuthorization(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#submitAuthorization");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | HTML page: the hosted login page, the consent page, the auto-submitting form for response_mode&#x3D;form_post, or an error page (unrecoverable requests are rendered as HTML errors instead of redirecting). |  -  |
| **303** | Authorization response delivered to the client&#39;s redirect_uri in the query (default) or fragment, carrying code, state and iss (or error / error_description) — JARM modes carry a single response JWT. A session_state cookie accompanies successful responses. |  * Location -  <br>  |
| **302** | Interstitial redirect: to the hosted login page, a social identity provider, the MFA / step-up challenge, the organization selector, or to logout for prompt&#x3D;login. |  * Location -  <br>  |
| **400** | HTML error page for malformed requests (unknown client, unregistered redirect_uri, invalid request object, …). |  -  |
| **429** | too_many_requests (JSON); Retry-After names the seconds to wait. |  -  |

<a id="submitDeviceVerification"></a>
# **submitDeviceVerification**
> String submitDeviceVerification(orgId)

Submit device verification

Browser form submission: code entry, or the approve / deny decision for a device. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      String result = apiInstance.submitDeviceVerification(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#submitDeviceVerification");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | HTML page: code entry form (with inline validation errors), the device consent page, or the success / denied / error result page. |  -  |
| **302** | Redirect to the hosted login page when no user session exists; the browser returns here after sign-in. |  * Location -  <br>  |
| **429** | HTML error page — too many attempts (Retry-After header). |  -  |

<a id="submitLoginJson"></a>
# **submitLoginJson**
> SubmitLoginJsonResponse submitLoginJson(orgId, submitLoginJsonRequest)

Programmatic (JSON) login for the authorization flow

Establishes the end-user browser session from JSON credentials so a following /oauth/authorize request issues a code without showing the hosted login page. Deliberately mints no tokens. Only accepted from trusted origins.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    SubmitLoginJsonRequest submitLoginJsonRequest = new SubmitLoginJsonRequest(); // SubmitLoginJsonRequest | 
    try {
      SubmitLoginJsonResponse result = apiInstance.submitLoginJson(orgId, submitLoginJsonRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#submitLoginJson");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **submitLoginJsonRequest** | [**SubmitLoginJsonRequest**](SubmitLoginJsonRequest.md)|  | |

### Return type

[**SubmitLoginJsonResponse**](SubmitLoginJsonResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Signed in (status&#x3D;complete — continue to /oauth/authorize) or a second factor is required (status&#x3D;mfa_required with the challenge page URL). |  -  |
| **400** | {\&quot;status\&quot;:\&quot;invalid_request\&quot;} or {\&quot;status\&quot;:\&quot;captcha_required\&quot;,\&quot;message\&quot;:…}. |  -  |
| **401** | {\&quot;status\&quot;:\&quot;invalid_credentials\&quot;}. |  -  |
| **403** | {\&quot;status\&quot;:\&quot;blocked\&quot;} or {\&quot;status\&quot;:\&quot;inactive\&quot;}; {\&quot;status\&quot;:\&quot;sso_required\&quot;,\&quot;redirect_url\&quot;:…} for an administrator of an organization that requires single sign-on for administrators. |  -  |
| **404** | {\&quot;status\&quot;:\&quot;not_found\&quot;} — unknown or inactive organization. |  -  |
| **429** | {\&quot;status\&quot;:\&quot;rate_limited\&quot;}; with a message when the limit of CAPTCHA checks was reached. |  -  |
| **503** | {\&quot;status\&quot;:\&quot;captcha_unavailable\&quot;,\&quot;message\&quot;:…}: the CAPTCHA provider could not be reached and the organization blocks sign-in then. |  -  |

<a id="submitOrgSelection"></a>
# **submitOrgSelection**
> String submitOrgSelection(orgId)

Submit organization selection

Stores the chosen organization in the session and resumes the pending authorization request. Not a JSON API.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      String result = apiInstance.submitOrgSelection(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#submitOrgSelection");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | HTML organization selector page. |  -  |
| **302** | Redirect to the hosted login page (no session) or back to /oauth/authorize once an organization is selected or none needs selecting. |  * Location -  <br>  |
| **404** | Unknown organization. |  -  |

<a id="token"></a>
# **token**
> TokenResponse token(orgId, grantType, code, redirectUri, codeVerifier, refreshToken, deviceCode, authReqId, scope, resource, authorizationDetails, subjectToken, subjectTokenType, actorToken, actorTokenType, requestedTokenType, audience, assertion, clientId, clientSecret, clientAssertionType, clientAssertion)

OAuth 2.1 token endpoint

Issues tokens for authorization_code, refresh_token, client_credentials, urn:ietf:params:oauth:grant-type:token-exchange (RFC 8693, with the ID-JAG, Txn-Token and Workload Authorization Grant profiles), urn:ietf:params:oauth:grant-type:jwt-bearer (RFC 7523: ID-JAG redemption by an authenticated client, or a Workload Authorization Grant of a registered workload identity provider, which needs no client authentication), urn:openid:params:grant-type:ciba and urn:ietf:params:oauth:grant-type:device_code. An agent that started a CIBA request with its own credential sends that credential as the bearer token when it collects the answer, with no client authentication. Accepts application/x-www-form-urlencoded or JSON bodies.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.OAuthApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure HTTP basic authorization: ClientAuth
    HttpBasicAuth ClientAuth = (HttpBasicAuth) defaultClient.getAuthentication("ClientAuth");
    ClientAuth.setUsername("YOUR USERNAME");
    ClientAuth.setPassword("YOUR PASSWORD");

    OAuthApi apiInstance = new OAuthApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String grantType = "grantType_example"; // String | 
    String code = "code_example"; // String | 
    URI redirectUri = new URI(); // URI | 
    String codeVerifier = "codeVerifier_example"; // String | 
    String refreshToken = "refreshToken_example"; // String | 
    String deviceCode = "deviceCode_example"; // String | 
    String authReqId = "authReqId_example"; // String | CIBA: the auth_req_id that the backchannel authentication endpoint returned.
    String scope = "scope_example"; // String | 
    URI resource = new URI(); // URI | RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists.
    String authorizationDetails = "authorizationDetails_example"; // String | RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details.
    String subjectToken = "subjectToken_example"; // String | Token exchange (RFC 8693)
    String subjectTokenType = "subjectTokenType_example"; // String | 
    String actorToken = "actorToken_example"; // String | 
    String actorTokenType = "actorTokenType_example"; // String | 
    String requestedTokenType = "requestedTokenType_example"; // String | Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience.
    String audience = "audience_example"; // String | Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for.
    String assertion = "assertion_example"; // String | JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt)
    String clientId = "clientId_example"; // String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
    String clientSecret = "clientSecret_example"; // String | client_secret_post
    String clientAssertionType = "clientAssertionType_example"; // String | 
    String clientAssertion = "clientAssertion_example"; // String | private_key_jwt (RFC 7523)
    try {
      TokenResponse result = apiInstance.token(orgId, grantType, code, redirectUri, codeVerifier, refreshToken, deviceCode, authReqId, scope, resource, authorizationDetails, subjectToken, subjectTokenType, actorToken, actorTokenType, requestedTokenType, audience, assertion, clientId, clientSecret, clientAssertionType, clientAssertion);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling OAuthApi#token");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **grantType** | **String**|  | |
| **code** | **String**|  | [optional] |
| **redirectUri** | **URI**|  | [optional] |
| **codeVerifier** | **String**|  | [optional] |
| **refreshToken** | **String**|  | [optional] |
| **deviceCode** | **String**|  | [optional] |
| **authReqId** | **String**| CIBA: the auth_req_id that the backchannel authentication endpoint returned. | [optional] |
| **scope** | **String**|  | [optional] |
| **resource** | **URI**| RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists. | [optional] |
| **authorizationDetails** | **String**| RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details. | [optional] |
| **subjectToken** | **String**| Token exchange (RFC 8693) | [optional] |
| **subjectTokenType** | **String**|  | [optional] |
| **actorToken** | **String**|  | [optional] |
| **actorTokenType** | **String**|  | [optional] |
| **requestedTokenType** | **String**| Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience. | [optional] |
| **audience** | **String**| Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for. | [optional] |
| **assertion** | **String**| JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt) | [optional] |
| **clientId** | **String**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **clientSecret** | **String**| client_secret_post | [optional] |
| **clientAssertionType** | **String**|  | [optional] |
| **clientAssertion** | **String**| private_key_jwt (RFC 7523) | [optional] |

### Return type

[**TokenResponse**](TokenResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

 - **Content-Type**: application/x-www-form-urlencoded
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Token response (RFC 6749 §5.1). Which optional members are present depends on the grant: refresh_token only when the client may use the refresh_token grant; id_token for authorization_code / CIBA / device grants with the openid scope; issued_token_type for token exchange (including ID-JAG and Txn-Token, whose token_type is N_A and which carry no scope unless scopes were granted); authorization_details (RFC 9396 §7) when the access token carries authorization details (a user grant that the person approved with them, or agent-initiated CIBA); jit_request_id and task_id only for agent-initiated CIBA. Always sent with Cache-Control: no-store. |  * DPoP-Nonce - Fresh server nonce when the request carried a DPoP proof (RFC 9449 §8). <br>  |
| **400** | invalid_request (also for more than one client authentication method) / invalid_grant / unauthorized_client (the client may not use this grant) / unsupported_grant_type / invalid_scope / invalid_target / invalid_authorization_details (RFC 9396: malformed, or not within the grant) / access_denied (an agent refused by a conditional access policy or not allowed to act for users; a user who denied a device or CIBA request): every token endpoint error but invalid_client is 400 (RFC 6749 §5.2). |  -  |
| **401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client authenticates by sending its client_id. |  * WWW-Authenticate -  <br>  |
| **403** | plan_limit_reached (a LumoAuth extension): the month&#39;s included machine-to-machine tokens or active agents are used on a plan without overage; error_description says which. |  -  |
| **429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

