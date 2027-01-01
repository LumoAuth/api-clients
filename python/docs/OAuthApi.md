# lumoauth_api_client.OAuthApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**authorize**](OAuthApi.md#authorize) | **GET** /orgs/{orgId}/api/v1/oauth/authorize | OAuth 2.1 / OIDC authorization endpoint
[**backchannel_authorize**](OAuthApi.md#backchannel_authorize) | **POST** /orgs/{orgId}/api/v1/oauth/bc-authorize | CIBA backchannel authentication request
[**check_email_first**](OAuthApi.md#check_email_first) | **POST** /orgs/{orgId}/api/v1/oauth/check-email | Sign-in methods for an email-first form
[**device_authorization**](OAuthApi.md#device_authorization) | **POST** /orgs/{orgId}/api/v1/oauth/device_authorization | Device authorization request (RFC 8628)
[**get_client_configuration**](OAuthApi.md#get_client_configuration) | **GET** /orgs/{orgId}/api/v1/connect/register/{clientId} | Read a dynamically registered client (RFC 7592 / OIDC DCR §4)
[**get_device_verification**](OAuthApi.md#get_device_verification) | **GET** /orgs/{orgId}/api/v1/oauth/device | Device verification page (RFC 8628 §3.3)
[**get_org_selection**](OAuthApi.md#get_org_selection) | **GET** /orgs/{orgId}/api/v1/oauth/org-select | Organization selector page
[**introspect**](OAuthApi.md#introspect) | **POST** /orgs/{orgId}/api/v1/oauth/introspect | Token introspection (RFC 7662)
[**par**](OAuthApi.md#par) | **POST** /orgs/{orgId}/api/v1/oauth/par | Pushed authorization request (RFC 9126)
[**register_client**](OAuthApi.md#register_client) | **POST** /orgs/{orgId}/api/v1/connect/register | Dynamic client registration (RFC 7591 / OIDC DCR)
[**request_magic_link**](OAuthApi.md#request_magic_link) | **POST** /orgs/{orgId}/api/v1/oauth/magic-link | Request a sign-in link by email
[**revoke**](OAuthApi.md#revoke) | **POST** /orgs/{orgId}/api/v1/oauth/revoke | Token revocation (RFC 7009)
[**social_callback**](OAuthApi.md#social_callback) | **GET** /orgs/{orgId}/api/v1/oauth/social/{provider}/callback | Social / enterprise identity-provider callback
[**social_callback_post**](OAuthApi.md#social_callback_post) | **POST** /orgs/{orgId}/api/v1/oauth/social/{provider}/callback | Social / enterprise identity-provider callback (form_post)
[**social_login**](OAuthApi.md#social_login) | **GET** /orgs/{orgId}/api/v1/oauth/social/{provider} | Start social / enterprise identity-provider login
[**submit_authorization**](OAuthApi.md#submit_authorization) | **POST** /orgs/{orgId}/api/v1/oauth/authorize | OAuth 2.1 / OIDC authorization endpoint (form submission)
[**submit_device_verification**](OAuthApi.md#submit_device_verification) | **POST** /orgs/{orgId}/api/v1/oauth/device | Submit device verification
[**submit_login_json**](OAuthApi.md#submit_login_json) | **POST** /orgs/{orgId}/api/v1/oauth/login/json | Programmatic (JSON) login for the authorization flow
[**submit_org_selection**](OAuthApi.md#submit_org_selection) | **POST** /orgs/{orgId}/api/v1/oauth/org-select | Submit organization selection
[**token**](OAuthApi.md#token) | **POST** /orgs/{orgId}/api/v1/oauth/token | OAuth 2.1 token endpoint


# **authorize**
> str authorize(org_id)

OAuth 2.1 / OIDC authorization endpoint

Browser-facing: validates the authorization request (query parameters, request object or PAR request_uri), renders the hosted login / consent pages and finally delivers the authorization response (code, state, iss, session_state — or a JARM JWT) to the client's redirect_uri in the requested response_mode. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # OAuth 2.1 / OIDC authorization endpoint
        api_response = api_instance.authorize(org_id)
        print("The response of OAuthApi->authorize:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->authorize: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

**str**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | HTML page: the hosted login page, the consent page, the auto-submitting form for response_mode&#x3D;form_post, or an error page (unrecoverable requests are rendered as HTML errors instead of redirecting). |  -  |
**303** | Authorization response delivered to the client&#39;s redirect_uri in the query (default) or fragment, carrying code, state and iss (or error / error_description) — JARM modes carry a single response JWT. A session_state cookie accompanies successful responses. |  * Location -  <br>  |
**302** | Interstitial redirect: to the hosted login page, a social identity provider, the MFA / step-up challenge, the organization selector, or to logout for prompt&#x3D;login. |  * Location -  <br>  |
**400** | HTML error page for malformed requests (unknown client, unregistered redirect_uri, invalid request object, …). |  -  |
**429** | too_many_requests (JSON); Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **backchannel_authorize**
> BackchannelAuthorizeResponse backchannel_authorize(org_id, scope, login_hint=login_hint, login_hint_token=login_hint_token, id_token_hint=id_token_hint, binding_message=binding_message, acr_values=acr_values, requested_expiry=requested_expiry, client_notification_token=client_notification_token, authorization_details=authorization_details, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)

CIBA backchannel authentication request

OpenID Connect Client-Initiated Backchannel Authentication (CIBA Core §7). Classic CIBA: an authenticated client identifies the end user with login_hint / id_token_hint / login_hint_token. Agent-initiated CIBA: an agent (Authorization: Bearer with its agent credential, optionally on behalf of a CIBA-enabled client via agent_id) asks a user to approve RFC 9396 authorization_details. Poll the token endpoint with grant_type=urn:openid:params:grant-type:ciba and the returned auth_req_id.

### Example

* Basic Authentication (ClientAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.backchannel_authorize_response import BackchannelAuthorizeResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure HTTP basic authorization: ClientAuth
configuration = lumoauth_api_client.Configuration(
    username = os.environ["USERNAME"],
    password = os.environ["PASSWORD"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    scope = 'scope_example' # str | 
    login_hint = 'login_hint_example' # str |  (optional)
    login_hint_token = 'login_hint_token_example' # str |  (optional)
    id_token_hint = 'id_token_hint_example' # str |  (optional)
    binding_message = 'binding_message_example' # str |  (optional)
    acr_values = 'acr_values_example' # str |  (optional)
    requested_expiry = 56 # int | Seconds. An application's request: only shortens the lifetime, which is 120 s; at least 30. An agent-initiated request: 30 to 600, default 300. A value outside the range is moved into it, not refused. (optional)
    client_notification_token = 'client_notification_token_example' # str |  (optional)
    authorization_details = 'authorization_details_example' # str |  (optional)
    client_id = 'client_id_example' # str | Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional)
    client_secret = 'client_secret_example' # str | client_secret_post (optional)
    client_assertion_type = 'client_assertion_type_example' # str |  (optional)
    client_assertion = 'client_assertion_example' # str | private_key_jwt (RFC 7523) (optional)

    try:
        # CIBA backchannel authentication request
        api_response = api_instance.backchannel_authorize(org_id, scope, login_hint=login_hint, login_hint_token=login_hint_token, id_token_hint=id_token_hint, binding_message=binding_message, acr_values=acr_values, requested_expiry=requested_expiry, client_notification_token=client_notification_token, authorization_details=authorization_details, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)
        print("The response of OAuthApi->backchannel_authorize:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->backchannel_authorize: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **scope** | **str**|  | 
 **login_hint** | **str**|  | [optional] 
 **login_hint_token** | **str**|  | [optional] 
 **id_token_hint** | **str**|  | [optional] 
 **binding_message** | **str**|  | [optional] 
 **acr_values** | **str**|  | [optional] 
 **requested_expiry** | **int**| Seconds. An application&#39;s request: only shortens the lifetime, which is 120 s; at least 30. An agent-initiated request: 30 to 600, default 300. A value outside the range is moved into it, not refused. | [optional] 
 **client_notification_token** | **str**|  | [optional] 
 **authorization_details** | **str**|  | [optional] 
 **client_id** | **str**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] 
 **client_secret** | **str**| client_secret_post | [optional] 
 **client_assertion_type** | **str**|  | [optional] 
 **client_assertion** | **str**| private_key_jwt (RFC 7523) | [optional] 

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
**200** | Authentication request accepted (CIBA Core §7.3). The hint is never confirmed: an unknown user yields an unstored auth_req_id of the same shape. interval is present for poll and ping delivery modes (always for agent-initiated requests). |  -  |
**400** | invalid_request (also for more than one client authentication method; an agent&#39;s Bearer / DPoP credential next to the application&#39;s credentials is not a second one), unauthorized_client (CIBA not enabled for the client or plan, or agent_id named but not authenticated by that agent), invalid_scope, missing_user_code / invalid_user_code or invalid_authorization_details (CIBA Core §13). |  -  |
**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. |  * WWW-Authenticate -  <br>  |
**403** | access_denied. Agent profile: the organization switched agent-initiated requests off, the agent may not act on behalf of users, the plan has no just-in-time agent permissions (with feature and upgrade), or an authorization policy denies the request for this agent. plan_limit_reached (with limit, included and current): the plan&#39;s monthly number of agent requests that wait for a person is used. Each of these is decided before the user is looked up, so the answer is the same for every hint. A refusal that depends on the user (an inactive account, a user outside the audience of the agent) is never an error: it is answered with 200 like an unknown user, and the reason is in the audit log. |  -  |
**429** | too_many_requests (rate limit exceeded; Retry-After names the seconds to wait), or slow_down when the target user already has too many pending requests. Agent profile: limit_exceeded when a limit rule refuses the request (with limit and retry_after), and too_many_pending_approvals when the agent or the review queue of the organization holds its largest number of waiting requests (with scope, max_pending, pending and retry_after). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **check_email_first**
> CheckEmailFirstResponse check_email_first(org_id, check_email_first_request)

Sign-in methods for an email-first form

For applications that render their own sign-in form. Returns the sign-in methods that the organization offers, so that the form can show the next step after an address was typed. The answer does not depend on the address: `exists` is always `true`, and a known address and a new one get the same answer. Takes no credential and signs nobody in. A browser request must come from one of the allowed origins of the application named by `client_id`.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.check_email_first_request import CheckEmailFirstRequest
from lumoauth_api_client.models.check_email_first_response import CheckEmailFirstResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    check_email_first_request = lumoauth_api_client.CheckEmailFirstRequest() # CheckEmailFirstRequest | 

    try:
        # Sign-in methods for an email-first form
        api_response = api_instance.check_email_first(org_id, check_email_first_request)
        print("The response of OAuthApi->check_email_first:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->check_email_first: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **check_email_first_request** | [**CheckEmailFirstRequest**](CheckEmailFirstRequest.md)|  | 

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
**200** | The organization&#39;s sign-in methods. The same for every address. |  -  |
**400** | &#x60;{\&quot;error\&quot;: …, \&quot;message\&quot;: …}&#x60; with error &#x60;invalid_request&#x60; or &#x60;invalid_client&#x60;. |  -  |
**403** | &#x60;{\&quot;error\&quot;:\&quot;origin_not_allowed\&quot;}&#x60;: the page that made the request is not one of the application&#39;s allowed origins. |  -  |
**404** | &#x60;{\&quot;error\&quot;:\&quot;not_found\&quot;}&#x60; for an unknown organization. |  -  |
**429** | &#x60;{\&quot;error\&quot;:\&quot;rate_limited\&quot;}&#x60;; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **device_authorization**
> DeviceAuthorizationResponse device_authorization(org_id, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion, scope=scope, resource=resource, authorization_details=authorization_details)

Device authorization request (RFC 8628)

Starts the device authorization grant for a client registered for urn:ietf:params:oauth:grant-type:device_code. Public clients send client_id only; confidential clients must authenticate. The device then polls the token endpoint with the device_code. RFC 9396 authorization_details is accepted as at the authorization endpoint: types that the organization defined and the client may request; the approval page shows them, and the token carries what the person approved.

### Example

* Basic Authentication (ClientAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.device_authorization_response import DeviceAuthorizationResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure HTTP basic authorization: ClientAuth
configuration = lumoauth_api_client.Configuration(
    username = os.environ["USERNAME"],
    password = os.environ["PASSWORD"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    client_id = 'client_id_example' # str | Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional)
    client_secret = 'client_secret_example' # str | client_secret_post (optional)
    client_assertion_type = 'client_assertion_type_example' # str |  (optional)
    client_assertion = 'client_assertion_example' # str | private_key_jwt (RFC 7523) (optional)
    scope = 'scope_example' # str | Space-separated scopes. (optional)
    resource = 'resource_example' # str | RFC 8707 resource indicator (repeat the field for several): the API that the access token is for. Validated as at the authorization endpoint (absolute URI without a fragment, within the client's audience URIs; invalid_target otherwise). The access token of the device grant is issued for these resources; its token request may name a subset of them. (optional)
    authorization_details = 'authorization_details_example' # str | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). The approval page shows them; the access token carries what the person approved. (optional)

    try:
        # Device authorization request (RFC 8628)
        api_response = api_instance.device_authorization(org_id, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion, scope=scope, resource=resource, authorization_details=authorization_details)
        print("The response of OAuthApi->device_authorization:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->device_authorization: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **client_id** | **str**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] 
 **client_secret** | **str**| client_secret_post | [optional] 
 **client_assertion_type** | **str**|  | [optional] 
 **client_assertion** | **str**| private_key_jwt (RFC 7523) | [optional] 
 **scope** | **str**| Space-separated scopes. | [optional] 
 **resource** | **str**| RFC 8707 resource indicator (repeat the field for several): the API that the access token is for. Validated as at the authorization endpoint (absolute URI without a fragment, within the client&#39;s audience URIs; invalid_target otherwise). The access token of the device grant is issued for these resources; its token request may name a subset of them. | [optional] 
 **authorization_details** | **str**| RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). The approval page shows them; the access token carries what the person approved. | [optional] 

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
**200** | Device authorization response (RFC 8628 §3.2). |  -  |
**400** | invalid_request (more than one client authentication method in the request), unauthorized_client (the client may not use the device grant), invalid_scope, invalid_target (a resource that is malformed or not registered for the client), or invalid_authorization_details (RFC 9396 §5: malformed, a type that the client may not request, or a field or action that the type does not allow). |  -  |
**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. Also for a missing client_id: a public client sends its client_id, a confidential client authenticates (by HTTP Basic it needs no client_id in the body). |  * WWW-Authenticate -  <br>  |
**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_client_configuration**
> RegisteredClientMetadata get_client_configuration(org_id, client_id)

Read a dynamically registered client (RFC 7592 / OIDC DCR §4)

Client configuration endpoint. Authenticated with the registration_access_token issued at registration (Authorization: Bearer), presented at the same issuer the client was registered under.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.registered_client_metadata import RegisteredClientMetadata
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    client_id = 'client_id_example' # str | 

    try:
        # Read a dynamically registered client (RFC 7592 / OIDC DCR §4)
        api_response = api_instance.get_client_configuration(org_id, client_id)
        print("The response of OAuthApi->get_client_configuration:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->get_client_configuration: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **client_id** | **str**|  | 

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
**200** | Registered client metadata (OIDC Dynamic Client Registration §4.3). Never includes client_secret or registration_access_token; optional members are omitted when empty or at their default. Sent with Cache-Control: no-store. |  -  |
**401** | invalid_token — registration access token missing, invalid, for another client, or presented at a different issuer than the registration (WWW-Authenticate: Bearer). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_device_verification**
> str get_device_verification(org_id)

Device verification page (RFC 8628 §3.3)

Browser page where the end user enters the user_code (or arrives via verification_uri_complete) and approves or denies the device. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Device verification page (RFC 8628 §3.3)
        api_response = api_instance.get_device_verification(org_id)
        print("The response of OAuthApi->get_device_verification:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->get_device_verification: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

**str**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | HTML page: code entry form (with inline validation errors), the device consent page, or the success / denied / error result page. |  -  |
**302** | Redirect to the hosted login page when no user session exists; the browser returns here after sign-in. |  * Location -  <br>  |
**429** | HTML error page — too many attempts (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_org_selection**
> str get_org_selection(org_id)

Organization selector page

Browser page shown during authorization when the signed-in user belongs to several organizations. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Organization selector page
        api_response = api_instance.get_org_selection(org_id)
        print("The response of OAuthApi->get_org_selection:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->get_org_selection: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

**str**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | HTML organization selector page. |  -  |
**302** | Redirect to the hosted login page (no session) or back to /oauth/authorize once an organization is selected or none needs selecting. |  * Location -  <br>  |
**404** | Unknown organization. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **introspect**
> IntrospectResponse introspect(org_id, token, token_type_hint=token_type_hint, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)

Token introspection (RFC 7662)

Resource servers query the active state and meta-information of an access or refresh token. Requires client (or agent) authentication. Always sent with Cache-Control: no-store.

### Example

* Basic Authentication (ClientAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.introspect_response import IntrospectResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure HTTP basic authorization: ClientAuth
configuration = lumoauth_api_client.Configuration(
    username = os.environ["USERNAME"],
    password = os.environ["PASSWORD"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    token = 'token_example' # str | 
    token_type_hint = 'token_type_hint_example' # str |  (optional)
    client_id = 'client_id_example' # str | The calling client, with client_secret (client_secret_post), or an agent's id with its secret or assertion. Not needed with HTTP Basic or a client assertion. A public client cannot introspect (401 invalid_client). (optional)
    client_secret = 'client_secret_example' # str | client_secret_post (optional)
    client_assertion_type = 'client_assertion_type_example' # str |  (optional)
    client_assertion = 'client_assertion_example' # str | private_key_jwt (RFC 7523) (optional)

    try:
        # Token introspection (RFC 7662)
        api_response = api_instance.introspect(org_id, token, token_type_hint=token_type_hint, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)
        print("The response of OAuthApi->introspect:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->introspect: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **token** | **str**|  | 
 **token_type_hint** | **str**|  | [optional] 
 **client_id** | **str**| The calling client, with client_secret (client_secret_post), or an agent&#39;s id with its secret or assertion. Not needed with HTTP Basic or a client assertion. A public client cannot introspect (401 invalid_client). | [optional] 
 **client_secret** | **str**| client_secret_post | [optional] 
 **client_assertion_type** | **str**|  | [optional] 
 **client_assertion** | **str**| private_key_jwt (RFC 7523) | [optional] 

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
**200** | Introspection response (RFC 7662 §2.2). An inactive, expired, revoked or unknown token yields only {\&quot;active\&quot;: false}. For an active token the optional members are present when known: username only for a user token that carries the email scope (opaque and JWT alike); iss/aud only for tokens bound to a client; nbf/jti only for JWT access tokens; empty-string values are omitted. |  -  |
**400** | invalid_request: token parameter missing, or more than one client authentication method in the request (RFC 6749 §2.3). |  -  |
**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client cannot introspect. |  * WWW-Authenticate -  <br>  |
**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **par**
> ParResponse par(org_id, response_type=response_type, redirect_uri=redirect_uri, scope=scope, state=state, nonce=nonce, code_challenge=code_challenge, code_challenge_method=code_challenge_method, request=request, resource=resource, prompt=prompt, login_hint=login_hint, authorization_details=authorization_details, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)

Pushed authorization request (RFC 9126)

Stores the authorization request parameters server-side and returns a request_uri for the authorization endpoint. Requires client authentication; a DPoP proof binds the resulting code to the key.

### Example

* Basic Authentication (ClientAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.par_response import ParResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure HTTP basic authorization: ClientAuth
configuration = lumoauth_api_client.Configuration(
    username = os.environ["USERNAME"],
    password = os.environ["PASSWORD"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    response_type = 'response_type_example' # str |  (optional)
    redirect_uri = 'redirect_uri_example' # str |  (optional)
    scope = 'scope_example' # str |  (optional)
    state = 'state_example' # str |  (optional)
    nonce = 'nonce_example' # str |  (optional)
    code_challenge = 'code_challenge_example' # str |  (optional)
    code_challenge_method = 'code_challenge_method_example' # str |  (optional)
    request = 'request_example' # str | A signed request object (JAR, RFC 9101). (optional)
    resource = 'resource_example' # str |  (optional)
    prompt = 'prompt_example' # str |  (optional)
    login_hint = 'login_hint_example' # str |  (optional)
    authorization_details = 'authorization_details_example' # str | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). Shown on the consent page; the grant carries what the person approved. (optional)
    client_id = 'client_id_example' # str | Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional)
    client_secret = 'client_secret_example' # str | client_secret_post (optional)
    client_assertion_type = 'client_assertion_type_example' # str |  (optional)
    client_assertion = 'client_assertion_example' # str | private_key_jwt (RFC 7523) (optional)

    try:
        # Pushed authorization request (RFC 9126)
        api_response = api_instance.par(org_id, response_type=response_type, redirect_uri=redirect_uri, scope=scope, state=state, nonce=nonce, code_challenge=code_challenge, code_challenge_method=code_challenge_method, request=request, resource=resource, prompt=prompt, login_hint=login_hint, authorization_details=authorization_details, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)
        print("The response of OAuthApi->par:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->par: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **response_type** | **str**|  | [optional] 
 **redirect_uri** | **str**|  | [optional] 
 **scope** | **str**|  | [optional] 
 **state** | **str**|  | [optional] 
 **nonce** | **str**|  | [optional] 
 **code_challenge** | **str**|  | [optional] 
 **code_challenge_method** | **str**|  | [optional] 
 **request** | **str**| A signed request object (JAR, RFC 9101). | [optional] 
 **resource** | **str**|  | [optional] 
 **prompt** | **str**|  | [optional] 
 **login_hint** | **str**|  | [optional] 
 **authorization_details** | **str**| RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). Shown on the consent page; the grant carries what the person approved. | [optional] 
 **client_id** | **str**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] 
 **client_secret** | **str**| client_secret_post | [optional] 
 **client_assertion_type** | **str**|  | [optional] 
 **client_assertion** | **str**| private_key_jwt (RFC 7523) | [optional] 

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
**201** | Pushed authorization request created (RFC 9126 §2.2). |  -  |
**400** | invalid_request (also for more than one client authentication method) / invalid_target / invalid_request_object / invalid_authorization_details (RFC 9396 §5), or the organization is unknown. |  -  |
**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. |  * WWW-Authenticate -  <br>  |
**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **register_client**
> RegisterClientResponse register_client(org_id, register_client_request)

Dynamic client registration (RFC 7591 / OIDC DCR)

Registers an OAuth client from a JSON metadata document. Authenticated with an initial access token (Authorization: Bearer) or an API key holding admin:clients:register; open registration applies when the organization allows it. Refused with invalid_client_metadata: grant_types other than authorization_code and refresh_token, response_types other than code and none, subject_type other than public, sector_identifier_uri, request_uris, userinfo_signed_response_alg, an id_token_signed_response_alg other than the organization's signing algorithm, and every encryption member (id_token_encrypted_response_*, userinfo_encrypted_response_*, request_object_encryption_*, authorization_encrypted_response_*).

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.register_client_request import RegisterClientRequest
from lumoauth_api_client.models.register_client_response import RegisterClientResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    register_client_request = lumoauth_api_client.RegisterClientRequest() # RegisterClientRequest | RFC 7591 client metadata.

    try:
        # Dynamic client registration (RFC 7591 / OIDC DCR)
        api_response = api_instance.register_client(org_id, register_client_request)
        print("The response of OAuthApi->register_client:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->register_client: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **register_client_request** | [**RegisterClientRequest**](RegisterClientRequest.md)| RFC 7591 client metadata. | 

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
**201** | Client registered (OIDC Dynamic Client Registration §3.2). client_secret / client_secret_expires_at only for confidential clients; registration_access_token and registration_client_uri when a registration access token was issued; the remaining optional members echo registered metadata and are omitted when empty or at their default. Sent with Cache-Control: no-store. |  -  |
**400** | invalid_request (invalid JSON / unknown organization), invalid_client_metadata or invalid_redirect_uri. |  -  |
**401** | invalid_token: the initial access token is missing or not valid (RFC 7591 §3, RFC 6750 §3.1). WWW-Authenticate: Bearer realm&#x3D;\&quot;Client Registration\&quot;, with error&#x3D;\&quot;invalid_token\&quot; when a token was sent. |  * WWW-Authenticate -  <br>  |
**403** | access_denied — dynamic registration disabled for this organization, or the API key is not authorized for it. |  -  |
**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **request_magic_link**
> RequestMagicLinkResponse request_magic_link(org_id, request_magic_link_request)

Request a sign-in link by email

For applications that render their own sign-in form. Mails a single-use sign-in link to the address when it belongs to an account of the organization, and gives the same answer when it does not. Signs nobody in and mints no tokens: the person opens the link, confirms on the hosted page, and is then sent to `return_to`, where the application starts its normal authorization flow. A browser request must come from one of the allowed origins of the application named by `client_id`.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.request_magic_link_request import RequestMagicLinkRequest
from lumoauth_api_client.models.request_magic_link_response import RequestMagicLinkResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    request_magic_link_request = lumoauth_api_client.RequestMagicLinkRequest() # RequestMagicLinkRequest | 

    try:
        # Request a sign-in link by email
        api_response = api_instance.request_magic_link(org_id, request_magic_link_request)
        print("The response of OAuthApi->request_magic_link:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->request_magic_link: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **request_magic_link_request** | [**RequestMagicLinkRequest**](RequestMagicLinkRequest.md)|  | 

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
**200** | The request was accepted. The answer is the same whether or not the address belongs to an account. |  -  |
**400** | &#x60;{\&quot;error\&quot;: …, \&quot;message\&quot;: …}&#x60; with error &#x60;invalid_request&#x60;, &#x60;invalid_client&#x60;, &#x60;invalid_return_to&#x60;, &#x60;captcha_required&#x60; or &#x60;captcha_failed&#x60;. |  -  |
**403** | &#x60;{\&quot;error\&quot;:\&quot;origin_not_allowed\&quot;}&#x60;: the page that made the request is not one of the application&#39;s allowed origins. |  -  |
**404** | &#x60;{\&quot;error\&quot;:\&quot;not_found\&quot;}&#x60; for an unknown organization, &#x60;{\&quot;error\&quot;:\&quot;magic_link_disabled\&quot;}&#x60; when the organization does not offer sign-in links. |  -  |
**429** | &#x60;{\&quot;error\&quot;:\&quot;rate_limited\&quot;}&#x60;. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **revoke**
> object revoke(org_id, token, token_type_hint=token_type_hint, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)

Token revocation (RFC 7009)

Revokes an access or refresh token (revoking a refresh token also revokes the access tokens issued with it). Requires client authentication. Always sent with Cache-Control: no-store.

### Example

* Basic Authentication (ClientAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure HTTP basic authorization: ClientAuth
configuration = lumoauth_api_client.Configuration(
    username = os.environ["USERNAME"],
    password = os.environ["PASSWORD"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    token = 'token_example' # str | 
    token_type_hint = 'token_type_hint_example' # str |  (optional)
    client_id = 'client_id_example' # str | Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional)
    client_secret = 'client_secret_example' # str | client_secret_post (optional)
    client_assertion_type = 'client_assertion_type_example' # str |  (optional)
    client_assertion = 'client_assertion_example' # str | private_key_jwt (RFC 7523) (optional)

    try:
        # Token revocation (RFC 7009)
        api_response = api_instance.revoke(org_id, token, token_type_hint=token_type_hint, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)
        print("The response of OAuthApi->revoke:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->revoke: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **token** | **str**|  | 
 **token_type_hint** | **str**|  | [optional] 
 **client_id** | **str**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] 
 **client_secret** | **str**| client_secret_post | [optional] 
 **client_assertion_type** | **str**|  | [optional] 
 **client_assertion** | **str**| private_key_jwt (RFC 7523) | [optional] 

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
**200** | The token of the calling client was revoked, or the token is unknown, expired or already revoked (RFC 7009 §2.2): 200 with an empty JSON object. |  -  |
**400** | invalid_request (token parameter missing, or more than one client authentication method in the request, RFC 6749 §2.3), unsupported_token_type, or invalid_grant: a live token that was issued to another client or agent is not revoked (RFC 7009 §2.1). |  -  |
**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client revokes its own tokens with its client_id. |  * WWW-Authenticate -  <br>  |
**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **social_callback**
> social_callback(org_id, provider)

Social / enterprise identity-provider callback

Receives the provider's authorization response (code + state), exchanges the code, verifies the ID token / fetches the profile, finds or provisions the user and signs them in. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    provider = 'provider_example' # str | 

    try:
        # Social / enterprise identity-provider callback
        api_instance.social_callback(org_id, provider)
    except Exception as e:
        print("Exception when calling OAuthApi->social_callback: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **provider** | **str**|  | 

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
**302** | Redirect: on success to the safe redirect target carried in the state (or the portal), to the MFA challenge when a second factor is required, to the login page with a verification notice when the signup must first be confirmed by email, or back to the hosted login page with a flash message on any failure. |  * Location -  <br>  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **social_callback_post**
> social_callback_post(org_id, provider)

Social / enterprise identity-provider callback (form_post)

Same as GET for providers that deliver the authorization response with response_mode=form_post. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    provider = 'provider_example' # str | 

    try:
        # Social / enterprise identity-provider callback (form_post)
        api_instance.social_callback_post(org_id, provider)
    except Exception as e:
        print("Exception when calling OAuthApi->social_callback_post: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **provider** | **str**|  | 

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
**302** | Redirect: on success to the safe redirect target carried in the state (or the portal), to the MFA challenge when a second factor is required, to the login page with a verification notice when the signup must first be confirmed by email, or back to the hosted login page with a flash message on any failure. |  * Location -  <br>  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **social_login**
> social_login(org_id, provider)

Start social / enterprise identity-provider login

Browser entry point used by the hosted login page. Generates a signed state (carrying the optional redirect_uri and client_id) and redirects to the provider's authorization endpoint. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    provider = 'provider_example' # str | 

    try:
        # Start social / enterprise identity-provider login
        api_instance.social_login(org_id, provider)
    except Exception as e:
        print("Exception when calling OAuthApi->social_login: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **provider** | **str**|  | 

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
**302** | Redirect to the external provider&#39;s authorization endpoint — or back to the hosted login page when the organization, provider or redirect target is invalid. |  * Location -  <br>  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **submit_authorization**
> str submit_authorization(org_id)

OAuth 2.1 / OIDC authorization endpoint (form submission)

Same as GET; also receives the consent form submission. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # OAuth 2.1 / OIDC authorization endpoint (form submission)
        api_response = api_instance.submit_authorization(org_id)
        print("The response of OAuthApi->submit_authorization:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->submit_authorization: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

**str**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | HTML page: the hosted login page, the consent page, the auto-submitting form for response_mode&#x3D;form_post, or an error page (unrecoverable requests are rendered as HTML errors instead of redirecting). |  -  |
**303** | Authorization response delivered to the client&#39;s redirect_uri in the query (default) or fragment, carrying code, state and iss (or error / error_description) — JARM modes carry a single response JWT. A session_state cookie accompanies successful responses. |  * Location -  <br>  |
**302** | Interstitial redirect: to the hosted login page, a social identity provider, the MFA / step-up challenge, the organization selector, or to logout for prompt&#x3D;login. |  * Location -  <br>  |
**400** | HTML error page for malformed requests (unknown client, unregistered redirect_uri, invalid request object, …). |  -  |
**429** | too_many_requests (JSON); Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **submit_device_verification**
> str submit_device_verification(org_id)

Submit device verification

Browser form submission: code entry, or the approve / deny decision for a device. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Submit device verification
        api_response = api_instance.submit_device_verification(org_id)
        print("The response of OAuthApi->submit_device_verification:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->submit_device_verification: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

**str**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | HTML page: code entry form (with inline validation errors), the device consent page, or the success / denied / error result page. |  -  |
**302** | Redirect to the hosted login page when no user session exists; the browser returns here after sign-in. |  * Location -  <br>  |
**429** | HTML error page — too many attempts (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **submit_login_json**
> SubmitLoginJsonResponse submit_login_json(org_id, submit_login_json_request)

Programmatic (JSON) login for the authorization flow

Establishes the end-user browser session from JSON credentials so a following /oauth/authorize request issues a code without showing the hosted login page. Deliberately mints no tokens. Only accepted from trusted origins.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.models.submit_login_json_request import SubmitLoginJsonRequest
from lumoauth_api_client.models.submit_login_json_response import SubmitLoginJsonResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    submit_login_json_request = lumoauth_api_client.SubmitLoginJsonRequest() # SubmitLoginJsonRequest | 

    try:
        # Programmatic (JSON) login for the authorization flow
        api_response = api_instance.submit_login_json(org_id, submit_login_json_request)
        print("The response of OAuthApi->submit_login_json:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->submit_login_json: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **submit_login_json_request** | [**SubmitLoginJsonRequest**](SubmitLoginJsonRequest.md)|  | 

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
**200** | Signed in (status&#x3D;complete — continue to /oauth/authorize) or a second factor is required (status&#x3D;mfa_required with the challenge page URL). |  -  |
**400** | {\&quot;status\&quot;:\&quot;invalid_request\&quot;} or {\&quot;status\&quot;:\&quot;captcha_required\&quot;,\&quot;message\&quot;:…}. |  -  |
**401** | {\&quot;status\&quot;:\&quot;invalid_credentials\&quot;}. |  -  |
**403** | {\&quot;status\&quot;:\&quot;blocked\&quot;} or {\&quot;status\&quot;:\&quot;inactive\&quot;}; {\&quot;status\&quot;:\&quot;sso_required\&quot;,\&quot;redirect_url\&quot;:…} for an administrator of an organization that requires single sign-on for administrators. |  -  |
**404** | {\&quot;status\&quot;:\&quot;not_found\&quot;} — unknown or inactive organization. |  -  |
**429** | {\&quot;status\&quot;:\&quot;rate_limited\&quot;}; with a message when the limit of CAPTCHA checks was reached. |  -  |
**503** | {\&quot;status\&quot;:\&quot;captcha_unavailable\&quot;,\&quot;message\&quot;:…}: the CAPTCHA provider could not be reached and the organization blocks sign-in then. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **submit_org_selection**
> str submit_org_selection(org_id)

Submit organization selection

Stores the chosen organization in the session and resumes the pending authorization request. Not a JSON API.

### Example


```python
import lumoauth_api_client
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)


# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # Submit organization selection
        api_response = api_instance.submit_org_selection(org_id)
        print("The response of OAuthApi->submit_org_selection:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->submit_org_selection: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

**str**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/html

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | HTML organization selector page. |  -  |
**302** | Redirect to the hosted login page (no session) or back to /oauth/authorize once an organization is selected or none needs selecting. |  * Location -  <br>  |
**404** | Unknown organization. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **token**
> TokenResponse token(org_id, grant_type, code=code, redirect_uri=redirect_uri, code_verifier=code_verifier, refresh_token=refresh_token, device_code=device_code, auth_req_id=auth_req_id, scope=scope, resource=resource, authorization_details=authorization_details, subject_token=subject_token, subject_token_type=subject_token_type, actor_token=actor_token, actor_token_type=actor_token_type, requested_token_type=requested_token_type, audience=audience, assertion=assertion, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)

OAuth 2.1 token endpoint

Issues tokens for authorization_code, refresh_token, client_credentials, urn:ietf:params:oauth:grant-type:token-exchange (RFC 8693, with the ID-JAG, Txn-Token and Workload Authorization Grant profiles), urn:ietf:params:oauth:grant-type:jwt-bearer (RFC 7523: ID-JAG redemption by an authenticated client, or a Workload Authorization Grant of a registered workload identity provider, which needs no client authentication), urn:openid:params:grant-type:ciba and urn:ietf:params:oauth:grant-type:device_code. An agent that started a CIBA request with its own credential sends that credential as the bearer token when it collects the answer, with no client authentication. Accepts application/x-www-form-urlencoded or JSON bodies.

### Example

* Basic Authentication (ClientAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.token_response import TokenResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure HTTP basic authorization: ClientAuth
configuration = lumoauth_api_client.Configuration(
    username = os.environ["USERNAME"],
    password = os.environ["PASSWORD"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.OAuthApi(api_client)
    org_id = 'org_id_example' # str | 
    grant_type = 'grant_type_example' # str | 
    code = 'code_example' # str |  (optional)
    redirect_uri = 'redirect_uri_example' # str |  (optional)
    code_verifier = 'code_verifier_example' # str |  (optional)
    refresh_token = 'refresh_token_example' # str |  (optional)
    device_code = 'device_code_example' # str |  (optional)
    auth_req_id = 'auth_req_id_example' # str | CIBA: the auth_req_id that the backchannel authentication endpoint returned. (optional)
    scope = 'scope_example' # str |  (optional)
    resource = 'resource_example' # str | RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists. (optional)
    authorization_details = 'authorization_details_example' # str | RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details. (optional)
    subject_token = 'subject_token_example' # str | Token exchange (RFC 8693) (optional)
    subject_token_type = 'subject_token_type_example' # str |  (optional)
    actor_token = 'actor_token_example' # str |  (optional)
    actor_token_type = 'actor_token_type_example' # str |  (optional)
    requested_token_type = 'requested_token_type_example' # str | Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience. (optional)
    audience = 'audience_example' # str | Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for. (optional)
    assertion = 'assertion_example' # str | JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt) (optional)
    client_id = 'client_id_example' # str | Required for a public client; a confidential client may authenticate with HTTP Basic instead. (optional)
    client_secret = 'client_secret_example' # str | client_secret_post (optional)
    client_assertion_type = 'client_assertion_type_example' # str |  (optional)
    client_assertion = 'client_assertion_example' # str | private_key_jwt (RFC 7523) (optional)

    try:
        # OAuth 2.1 token endpoint
        api_response = api_instance.token(org_id, grant_type, code=code, redirect_uri=redirect_uri, code_verifier=code_verifier, refresh_token=refresh_token, device_code=device_code, auth_req_id=auth_req_id, scope=scope, resource=resource, authorization_details=authorization_details, subject_token=subject_token, subject_token_type=subject_token_type, actor_token=actor_token, actor_token_type=actor_token_type, requested_token_type=requested_token_type, audience=audience, assertion=assertion, client_id=client_id, client_secret=client_secret, client_assertion_type=client_assertion_type, client_assertion=client_assertion)
        print("The response of OAuthApi->token:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling OAuthApi->token: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **grant_type** | **str**|  | 
 **code** | **str**|  | [optional] 
 **redirect_uri** | **str**|  | [optional] 
 **code_verifier** | **str**|  | [optional] 
 **refresh_token** | **str**|  | [optional] 
 **device_code** | **str**|  | [optional] 
 **auth_req_id** | **str**| CIBA: the auth_req_id that the backchannel authentication endpoint returned. | [optional] 
 **scope** | **str**|  | [optional] 
 **resource** | **str**| RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists. | [optional] 
 **authorization_details** | **str**| RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details. | [optional] 
 **subject_token** | **str**| Token exchange (RFC 8693) | [optional] 
 **subject_token_type** | **str**|  | [optional] 
 **actor_token** | **str**|  | [optional] 
 **actor_token_type** | **str**|  | [optional] 
 **requested_token_type** | **str**| Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience. | [optional] 
 **audience** | **str**| Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for. | [optional] 
 **assertion** | **str**| JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt) | [optional] 
 **client_id** | **str**| Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] 
 **client_secret** | **str**| client_secret_post | [optional] 
 **client_assertion_type** | **str**|  | [optional] 
 **client_assertion** | **str**| private_key_jwt (RFC 7523) | [optional] 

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
**200** | Token response (RFC 6749 §5.1). Which optional members are present depends on the grant: refresh_token only when the client may use the refresh_token grant; id_token for authorization_code / CIBA / device grants with the openid scope; issued_token_type for token exchange (including ID-JAG and Txn-Token, whose token_type is N_A and which carry no scope unless scopes were granted); authorization_details (RFC 9396 §7) when the access token carries authorization details (a user grant that the person approved with them, or agent-initiated CIBA); jit_request_id and task_id only for agent-initiated CIBA. Always sent with Cache-Control: no-store. |  * DPoP-Nonce - Fresh server nonce when the request carried a DPoP proof (RFC 9449 §8). <br>  |
**400** | invalid_request (also for more than one client authentication method) / invalid_grant / unauthorized_client (the client may not use this grant) / unsupported_grant_type / invalid_scope / invalid_target / invalid_authorization_details (RFC 9396: malformed, or not within the grant) / access_denied (an agent refused by a conditional access policy or not allowed to act for users; a user who denied a device or CIBA request): every token endpoint error but invalid_client is 400 (RFC 6749 §5.2). |  -  |
**401** | invalid_client: client authentication failed (unknown or inactive client, no client authentication, a wrong credential, or a method the client may not use). Always 401, with WWW-Authenticate. A public client authenticates by sending its client_id. |  * WWW-Authenticate -  <br>  |
**403** | plan_limit_reached (a LumoAuth extension): the month&#39;s included machine-to-machine tokens or active agents are used on a plan without overage; error_description says which. |  -  |
**429** | too_many_requests — rate limit exceeded; Retry-After names the seconds to wait. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

