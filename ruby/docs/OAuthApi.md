# LumoAuthApiClient::OAuthApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**authorize**](OAuthApi.md#authorize) | **GET** /orgs/{orgId}/api/v1/oauth/authorize | OAuth 2.1 / OIDC authorization endpoint |
| [**backchannel_authorize**](OAuthApi.md#backchannel_authorize) | **POST** /orgs/{orgId}/api/v1/oauth/bc-authorize | CIBA backchannel authentication request |
| [**check_email_first**](OAuthApi.md#check_email_first) | **POST** /orgs/{orgId}/api/v1/oauth/check-email | Sign-in methods for an email-first form |
| [**device_authorization**](OAuthApi.md#device_authorization) | **POST** /orgs/{orgId}/api/v1/oauth/device_authorization | Device authorization request (RFC 8628) |
| [**get_client_configuration**](OAuthApi.md#get_client_configuration) | **GET** /orgs/{orgId}/api/v1/connect/register/{clientId} | Read a dynamically registered client (RFC 7592 / OIDC DCR §4) |
| [**get_device_verification**](OAuthApi.md#get_device_verification) | **GET** /orgs/{orgId}/api/v1/oauth/device | Device verification page (RFC 8628 §3.3) |
| [**get_org_selection**](OAuthApi.md#get_org_selection) | **GET** /orgs/{orgId}/api/v1/oauth/org-select | Organization selector page |
| [**introspect**](OAuthApi.md#introspect) | **POST** /orgs/{orgId}/api/v1/oauth/introspect | Token introspection (RFC 7662) |
| [**par**](OAuthApi.md#par) | **POST** /orgs/{orgId}/api/v1/oauth/par | Pushed authorization request (RFC 9126) |
| [**register_client**](OAuthApi.md#register_client) | **POST** /orgs/{orgId}/api/v1/connect/register | Dynamic client registration (RFC 7591 / OIDC DCR) |
| [**request_magic_link**](OAuthApi.md#request_magic_link) | **POST** /orgs/{orgId}/api/v1/oauth/magic-link | Request a sign-in link by email |
| [**revoke**](OAuthApi.md#revoke) | **POST** /orgs/{orgId}/api/v1/oauth/revoke | Token revocation (RFC 7009) |
| [**social_callback**](OAuthApi.md#social_callback) | **GET** /orgs/{orgId}/api/v1/oauth/social/{provider}/callback | Social / enterprise identity-provider callback |
| [**social_callback_post**](OAuthApi.md#social_callback_post) | **POST** /orgs/{orgId}/api/v1/oauth/social/{provider}/callback | Social / enterprise identity-provider callback (form_post) |
| [**social_login**](OAuthApi.md#social_login) | **GET** /orgs/{orgId}/api/v1/oauth/social/{provider} | Start social / enterprise identity-provider login |
| [**submit_authorization**](OAuthApi.md#submit_authorization) | **POST** /orgs/{orgId}/api/v1/oauth/authorize | OAuth 2.1 / OIDC authorization endpoint (form submission) |
| [**submit_device_verification**](OAuthApi.md#submit_device_verification) | **POST** /orgs/{orgId}/api/v1/oauth/device | Submit device verification |
| [**submit_login_json**](OAuthApi.md#submit_login_json) | **POST** /orgs/{orgId}/api/v1/oauth/login/json | Programmatic (JSON) login for the authorization flow |
| [**submit_org_selection**](OAuthApi.md#submit_org_selection) | **POST** /orgs/{orgId}/api/v1/oauth/org-select | Submit organization selection |
| [**token**](OAuthApi.md#token) | **POST** /orgs/{orgId}/api/v1/oauth/token | OAuth 2.1 token endpoint |


## authorize

> String authorize(org_id)

OAuth 2.1 / OIDC authorization endpoint

Browser-facing: validates the authorization request (query parameters, request object or PAR request_uri), renders the hosted login / consent pages and finally delivers the authorization response (code, state, iss, session_state — or a JARM JWT) to the client's redirect_uri in the requested response_mode. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 

begin
  # OAuth 2.1 / OIDC authorization endpoint
  result = api_instance.authorize(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->authorize: #{e}"
end
```

#### Using the authorize_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(String, Integer, Hash)> authorize_with_http_info(org_id)

```ruby
begin
  # OAuth 2.1 / OIDC authorization endpoint
  data, status_code, headers = api_instance.authorize_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => String
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->authorize_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/html


## backchannel_authorize

> <BackchannelAuthorizeResponse> backchannel_authorize(org_id, scope, opts)

CIBA backchannel authentication request

OpenID Connect Client-Initiated Backchannel Authentication (CIBA Core §7). Classic CIBA: an authenticated client identifies the end user with login_hint / id_token_hint / login_hint_token. Agent-initiated CIBA: an agent (Authorization: Bearer with its agent credential, optionally on behalf of a CIBA-enabled client via agent_id) asks a user to approve RFC 9396 authorization_details. Poll the token endpoint with grant_type=urn:openid:params:grant-type:ciba and the returned auth_req_id.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure HTTP basic authorization: ClientAuth
  config.username = 'YOUR USERNAME'
  config.password = 'YOUR PASSWORD'
end

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
scope = 'scope_example' # String | 
opts = {
  login_hint: 'login_hint_example', # String | 
  login_hint_token: 'login_hint_token_example', # String | 
  id_token_hint: 'id_token_hint_example', # String | 
  binding_message: 'binding_message_example', # String | 
  acr_values: 'acr_values_example', # String | 
  requested_expiry: 56, # Integer | Seconds. An application's request: only shortens the lifetime, which is 120 s; at least 30. An agent-initiated request: 30 to 600, default 300. A value outside the range is moved into it, not refused.
  client_notification_token: 'client_notification_token_example', # String | 
  authorization_details: 'authorization_details_example', # String | 
  client_id: 'client_id_example', # String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
  client_secret: 'client_secret_example', # String | client_secret_post
  client_assertion_type: 'client_assertion_type_example', # String | 
  client_assertion: 'client_assertion_example' # String | private_key_jwt (RFC 7523)
}

begin
  # CIBA backchannel authentication request
  result = api_instance.backchannel_authorize(org_id, scope, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->backchannel_authorize: #{e}"
end
```

#### Using the backchannel_authorize_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<BackchannelAuthorizeResponse>, Integer, Hash)> backchannel_authorize_with_http_info(org_id, scope, opts)

```ruby
begin
  # CIBA backchannel authentication request
  data, status_code, headers = api_instance.backchannel_authorize_with_http_info(org_id, scope, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <BackchannelAuthorizeResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->backchannel_authorize_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **scope** | **String** |  |  |
| **login_hint** | **String** |  | [optional] |
| **login_hint_token** | **String** |  | [optional] |
| **id_token_hint** | **String** |  | [optional] |
| **binding_message** | **String** |  | [optional] |
| **acr_values** | **String** |  | [optional] |
| **requested_expiry** | **Integer** | Seconds. An application&#39;s request: only shortens the lifetime, which is 120 s; at least 30. An agent-initiated request: 30 to 600, default 300. A value outside the range is moved into it, not refused. | [optional] |
| **client_notification_token** | **String** |  | [optional] |
| **authorization_details** | **String** |  | [optional] |
| **client_id** | **String** | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **client_secret** | **String** | client_secret_post | [optional] |
| **client_assertion_type** | **String** |  | [optional] |
| **client_assertion** | **String** | private_key_jwt (RFC 7523) | [optional] |

### Return type

[**BackchannelAuthorizeResponse**](BackchannelAuthorizeResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json


## check_email_first

> <CheckEmailFirstResponse> check_email_first(org_id, check_email_first_request)

Sign-in methods for an email-first form

For applications that render their own sign-in form. Returns the sign-in methods that the organization offers, so that the form can show the next step after an address was typed. The answer does not depend on the address: `exists` is always `true`, and a known address and a new one get the same answer. Takes no credential and signs nobody in. A browser request must come from one of the allowed origins of the application named by `client_id`.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
check_email_first_request = LumoAuthApiClient::CheckEmailFirstRequest.new({email: 'email_example', client_id: 'client_id_example'}) # CheckEmailFirstRequest | 

begin
  # Sign-in methods for an email-first form
  result = api_instance.check_email_first(org_id, check_email_first_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->check_email_first: #{e}"
end
```

#### Using the check_email_first_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<CheckEmailFirstResponse>, Integer, Hash)> check_email_first_with_http_info(org_id, check_email_first_request)

```ruby
begin
  # Sign-in methods for an email-first form
  data, status_code, headers = api_instance.check_email_first_with_http_info(org_id, check_email_first_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <CheckEmailFirstResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->check_email_first_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **check_email_first_request** | [**CheckEmailFirstRequest**](CheckEmailFirstRequest.md) |  |  |

### Return type

[**CheckEmailFirstResponse**](CheckEmailFirstResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## device_authorization

> <DeviceAuthorizationResponse> device_authorization(org_id, opts)

Device authorization request (RFC 8628)

Starts the device authorization grant for a client registered for urn:ietf:params:oauth:grant-type:device_code. Public clients send client_id only; confidential clients must authenticate. The device then polls the token endpoint with the device_code. RFC 9396 authorization_details is accepted as at the authorization endpoint: types that the organization defined and the client may request; the approval page shows them, and the token carries what the person approved.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure HTTP basic authorization: ClientAuth
  config.username = 'YOUR USERNAME'
  config.password = 'YOUR PASSWORD'
end

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
opts = {
  client_id: 'client_id_example', # String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
  client_secret: 'client_secret_example', # String | client_secret_post
  client_assertion_type: 'client_assertion_type_example', # String | 
  client_assertion: 'client_assertion_example', # String | private_key_jwt (RFC 7523)
  scope: 'scope_example', # String | Space-separated scopes.
  resource: 'resource_example', # String | RFC 8707 resource indicator (repeat the field for several): the API that the access token is for. Validated as at the authorization endpoint (absolute URI without a fragment, within the client's audience URIs; invalid_target otherwise). The access token of the device grant is issued for these resources; its token request may name a subset of them.
  authorization_details: 'authorization_details_example' # String | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). The approval page shows them; the access token carries what the person approved.
}

begin
  # Device authorization request (RFC 8628)
  result = api_instance.device_authorization(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->device_authorization: #{e}"
end
```

#### Using the device_authorization_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<DeviceAuthorizationResponse>, Integer, Hash)> device_authorization_with_http_info(org_id, opts)

```ruby
begin
  # Device authorization request (RFC 8628)
  data, status_code, headers = api_instance.device_authorization_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <DeviceAuthorizationResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->device_authorization_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **client_secret** | **String** | client_secret_post | [optional] |
| **client_assertion_type** | **String** |  | [optional] |
| **client_assertion** | **String** | private_key_jwt (RFC 7523) | [optional] |
| **scope** | **String** | Space-separated scopes. | [optional] |
| **resource** | **String** | RFC 8707 resource indicator (repeat the field for several): the API that the access token is for. Validated as at the authorization endpoint (absolute URI without a fragment, within the client&#39;s audience URIs; invalid_target otherwise). The access token of the device grant is issued for these resources; its token request may name a subset of them. | [optional] |
| **authorization_details** | **String** | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). The approval page shows them; the access token carries what the person approved. | [optional] |

### Return type

[**DeviceAuthorizationResponse**](DeviceAuthorizationResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json


## get_client_configuration

> <RegisteredClientMetadata> get_client_configuration(org_id, client_id)

Read a dynamically registered client (RFC 7592 / OIDC DCR §4)

Client configuration endpoint. Authenticated with the registration_access_token issued at registration (Authorization: Bearer), presented at the same issuer the client was registered under.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # Read a dynamically registered client (RFC 7592 / OIDC DCR §4)
  result = api_instance.get_client_configuration(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->get_client_configuration: #{e}"
end
```

#### Using the get_client_configuration_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<RegisteredClientMetadata>, Integer, Hash)> get_client_configuration_with_http_info(org_id, client_id)

```ruby
begin
  # Read a dynamically registered client (RFC 7592 / OIDC DCR §4)
  data, status_code, headers = api_instance.get_client_configuration_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <RegisteredClientMetadata>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->get_client_configuration_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**RegisteredClientMetadata**](RegisteredClientMetadata.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_device_verification

> String get_device_verification(org_id)

Device verification page (RFC 8628 §3.3)

Browser page where the end user enters the user_code (or arrives via verification_uri_complete) and approves or denies the device. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 

begin
  # Device verification page (RFC 8628 §3.3)
  result = api_instance.get_device_verification(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->get_device_verification: #{e}"
end
```

#### Using the get_device_verification_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(String, Integer, Hash)> get_device_verification_with_http_info(org_id)

```ruby
begin
  # Device verification page (RFC 8628 §3.3)
  data, status_code, headers = api_instance.get_device_verification_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => String
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->get_device_verification_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/html


## get_org_selection

> String get_org_selection(org_id)

Organization selector page

Browser page shown during authorization when the signed-in user belongs to several organizations. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 

begin
  # Organization selector page
  result = api_instance.get_org_selection(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->get_org_selection: #{e}"
end
```

#### Using the get_org_selection_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(String, Integer, Hash)> get_org_selection_with_http_info(org_id)

```ruby
begin
  # Organization selector page
  data, status_code, headers = api_instance.get_org_selection_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => String
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->get_org_selection_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/html


## introspect

> <IntrospectResponse> introspect(org_id, token, opts)

Token introspection (RFC 7662)

Resource servers query the active state and meta-information of an access or refresh token. Requires client (or agent) authentication. Always sent with Cache-Control: no-store.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure HTTP basic authorization: ClientAuth
  config.username = 'YOUR USERNAME'
  config.password = 'YOUR PASSWORD'
end

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
token = 'token_example' # String | 
opts = {
  token_type_hint: 'access_token', # String | 
  client_id: 'client_id_example', # String | The calling client, with client_secret (client_secret_post), or an agent's id with its secret or assertion. Not needed with HTTP Basic or a client assertion. A public client cannot introspect (401 invalid_client).
  client_secret: 'client_secret_example', # String | client_secret_post
  client_assertion_type: 'client_assertion_type_example', # String | 
  client_assertion: 'client_assertion_example' # String | private_key_jwt (RFC 7523)
}

begin
  # Token introspection (RFC 7662)
  result = api_instance.introspect(org_id, token, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->introspect: #{e}"
end
```

#### Using the introspect_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<IntrospectResponse>, Integer, Hash)> introspect_with_http_info(org_id, token, opts)

```ruby
begin
  # Token introspection (RFC 7662)
  data, status_code, headers = api_instance.introspect_with_http_info(org_id, token, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <IntrospectResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->introspect_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **token** | **String** |  |  |
| **token_type_hint** | **String** |  | [optional] |
| **client_id** | **String** | The calling client, with client_secret (client_secret_post), or an agent&#39;s id with its secret or assertion. Not needed with HTTP Basic or a client assertion. A public client cannot introspect (401 invalid_client). | [optional] |
| **client_secret** | **String** | client_secret_post | [optional] |
| **client_assertion_type** | **String** |  | [optional] |
| **client_assertion** | **String** | private_key_jwt (RFC 7523) | [optional] |

### Return type

[**IntrospectResponse**](IntrospectResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json


## par

> <ParResponse> par(org_id, opts)

Pushed authorization request (RFC 9126)

Stores the authorization request parameters server-side and returns a request_uri for the authorization endpoint. Requires client authentication; a DPoP proof binds the resulting code to the key.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure HTTP basic authorization: ClientAuth
  config.username = 'YOUR USERNAME'
  config.password = 'YOUR PASSWORD'
end

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
opts = {
  response_type: 'response_type_example', # String | 
  redirect_uri: 'redirect_uri_example', # String | 
  scope: 'scope_example', # String | 
  state: 'state_example', # String | 
  nonce: 'nonce_example', # String | 
  code_challenge: 'code_challenge_example', # String | 
  code_challenge_method: 'code_challenge_method_example', # String | 
  request: 'request_example', # String | A signed request object (JAR, RFC 9101).
  resource: 'resource_example', # String | 
  prompt: 'prompt_example', # String | 
  login_hint: 'login_hint_example', # String | 
  authorization_details: 'authorization_details_example', # String | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). Shown on the consent page; the grant carries what the person approved.
  client_id: 'client_id_example', # String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
  client_secret: 'client_secret_example', # String | client_secret_post
  client_assertion_type: 'client_assertion_type_example', # String | 
  client_assertion: 'client_assertion_example' # String | private_key_jwt (RFC 7523)
}

begin
  # Pushed authorization request (RFC 9126)
  result = api_instance.par(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->par: #{e}"
end
```

#### Using the par_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<ParResponse>, Integer, Hash)> par_with_http_info(org_id, opts)

```ruby
begin
  # Pushed authorization request (RFC 9126)
  data, status_code, headers = api_instance.par_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <ParResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->par_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **response_type** | **String** |  | [optional] |
| **redirect_uri** | **String** |  | [optional] |
| **scope** | **String** |  | [optional] |
| **state** | **String** |  | [optional] |
| **nonce** | **String** |  | [optional] |
| **code_challenge** | **String** |  | [optional] |
| **code_challenge_method** | **String** |  | [optional] |
| **request** | **String** | A signed request object (JAR, RFC 9101). | [optional] |
| **resource** | **String** |  | [optional] |
| **prompt** | **String** |  | [optional] |
| **login_hint** | **String** |  | [optional] |
| **authorization_details** | **String** | RFC 9396: a JSON array of authorization details objects, each with a type that the organization defined and the client may request (at most 10 objects, 8,192 bytes). Shown on the consent page; the grant carries what the person approved. | [optional] |
| **client_id** | **String** | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **client_secret** | **String** | client_secret_post | [optional] |
| **client_assertion_type** | **String** |  | [optional] |
| **client_assertion** | **String** | private_key_jwt (RFC 7523) | [optional] |

### Return type

[**ParResponse**](ParResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json


## register_client

> <RegisterClientResponse> register_client(org_id, register_client_request)

Dynamic client registration (RFC 7591 / OIDC DCR)

Registers an OAuth client from a JSON metadata document. Authenticated with an initial access token (Authorization: Bearer) or an API key holding admin:clients:register; open registration applies when the organization allows it. Refused with invalid_client_metadata: grant_types other than authorization_code and refresh_token, response_types other than code and none, subject_type other than public, sector_identifier_uri, request_uris, userinfo_signed_response_alg, an id_token_signed_response_alg other than the organization's signing algorithm, and every encryption member (id_token_encrypted_response_*, userinfo_encrypted_response_*, request_object_encryption_*, authorization_encrypted_response_*).

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure API key authorization: ApiKeyAuth
  config.api_key['X-API-Key'] = 'YOUR API KEY'
  # Uncomment the following line to set a prefix for the API key, e.g. 'Bearer' (defaults to nil)
  # config.api_key_prefix['X-API-Key'] = 'Bearer'

  # Configure Bearer authorization (JWT): BearerAuth
  config.access_token = 'YOUR_BEARER_TOKEN'
end

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
register_client_request = LumoAuthApiClient::RegisterClientRequest.new # RegisterClientRequest | RFC 7591 client metadata.

begin
  # Dynamic client registration (RFC 7591 / OIDC DCR)
  result = api_instance.register_client(org_id, register_client_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->register_client: #{e}"
end
```

#### Using the register_client_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<RegisterClientResponse>, Integer, Hash)> register_client_with_http_info(org_id, register_client_request)

```ruby
begin
  # Dynamic client registration (RFC 7591 / OIDC DCR)
  data, status_code, headers = api_instance.register_client_with_http_info(org_id, register_client_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <RegisterClientResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->register_client_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **register_client_request** | [**RegisterClientRequest**](RegisterClientRequest.md) | RFC 7591 client metadata. |  |

### Return type

[**RegisterClientResponse**](RegisterClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## request_magic_link

> <RequestMagicLinkResponse> request_magic_link(org_id, request_magic_link_request)

Request a sign-in link by email

For applications that render their own sign-in form. Mails a single-use sign-in link to the address when it belongs to an account of the organization, and gives the same answer when it does not. Signs nobody in and mints no tokens: the person opens the link, confirms on the hosted page, and is then sent to `return_to`, where the application starts its normal authorization flow. A browser request must come from one of the allowed origins of the application named by `client_id`.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
request_magic_link_request = LumoAuthApiClient::RequestMagicLinkRequest.new({email: 'email_example', client_id: 'client_id_example'}) # RequestMagicLinkRequest | 

begin
  # Request a sign-in link by email
  result = api_instance.request_magic_link(org_id, request_magic_link_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->request_magic_link: #{e}"
end
```

#### Using the request_magic_link_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<RequestMagicLinkResponse>, Integer, Hash)> request_magic_link_with_http_info(org_id, request_magic_link_request)

```ruby
begin
  # Request a sign-in link by email
  data, status_code, headers = api_instance.request_magic_link_with_http_info(org_id, request_magic_link_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <RequestMagicLinkResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->request_magic_link_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **request_magic_link_request** | [**RequestMagicLinkRequest**](RequestMagicLinkRequest.md) |  |  |

### Return type

[**RequestMagicLinkResponse**](RequestMagicLinkResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## revoke

> Object revoke(org_id, token, opts)

Token revocation (RFC 7009)

Revokes an access or refresh token (revoking a refresh token also revokes the access tokens issued with it). Requires client authentication. Always sent with Cache-Control: no-store.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure HTTP basic authorization: ClientAuth
  config.username = 'YOUR USERNAME'
  config.password = 'YOUR PASSWORD'
end

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
token = 'token_example' # String | 
opts = {
  token_type_hint: 'access_token', # String | 
  client_id: 'client_id_example', # String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
  client_secret: 'client_secret_example', # String | client_secret_post
  client_assertion_type: 'client_assertion_type_example', # String | 
  client_assertion: 'client_assertion_example' # String | private_key_jwt (RFC 7523)
}

begin
  # Token revocation (RFC 7009)
  result = api_instance.revoke(org_id, token, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->revoke: #{e}"
end
```

#### Using the revoke_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(Object, Integer, Hash)> revoke_with_http_info(org_id, token, opts)

```ruby
begin
  # Token revocation (RFC 7009)
  data, status_code, headers = api_instance.revoke_with_http_info(org_id, token, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => Object
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->revoke_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **token** | **String** |  |  |
| **token_type_hint** | **String** |  | [optional] |
| **client_id** | **String** | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **client_secret** | **String** | client_secret_post | [optional] |
| **client_assertion_type** | **String** |  | [optional] |
| **client_assertion** | **String** | private_key_jwt (RFC 7523) | [optional] |

### Return type

**Object**

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json


## social_callback

> social_callback(org_id, provider)

Social / enterprise identity-provider callback

Receives the provider's authorization response (code + state), exchanges the code, verifies the ID token / fetches the profile, finds or provisions the user and signs them in. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
provider = 'provider_example' # String | 

begin
  # Social / enterprise identity-provider callback
  api_instance.social_callback(org_id, provider)
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->social_callback: #{e}"
end
```

#### Using the social_callback_with_http_info variant

This returns an Array which contains the response data (`nil` in this case), status code and headers.

> <Array(nil, Integer, Hash)> social_callback_with_http_info(org_id, provider)

```ruby
begin
  # Social / enterprise identity-provider callback
  data, status_code, headers = api_instance.social_callback_with_http_info(org_id, provider)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => nil
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->social_callback_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **provider** | **String** |  |  |

### Return type

nil (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


## social_callback_post

> social_callback_post(org_id, provider)

Social / enterprise identity-provider callback (form_post)

Same as GET for providers that deliver the authorization response with response_mode=form_post. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
provider = 'provider_example' # String | 

begin
  # Social / enterprise identity-provider callback (form_post)
  api_instance.social_callback_post(org_id, provider)
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->social_callback_post: #{e}"
end
```

#### Using the social_callback_post_with_http_info variant

This returns an Array which contains the response data (`nil` in this case), status code and headers.

> <Array(nil, Integer, Hash)> social_callback_post_with_http_info(org_id, provider)

```ruby
begin
  # Social / enterprise identity-provider callback (form_post)
  data, status_code, headers = api_instance.social_callback_post_with_http_info(org_id, provider)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => nil
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->social_callback_post_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **provider** | **String** |  |  |

### Return type

nil (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


## social_login

> social_login(org_id, provider)

Start social / enterprise identity-provider login

Browser entry point used by the hosted login page. Generates a signed state (carrying the optional redirect_uri and client_id) and redirects to the provider's authorization endpoint. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
provider = 'provider_example' # String | 

begin
  # Start social / enterprise identity-provider login
  api_instance.social_login(org_id, provider)
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->social_login: #{e}"
end
```

#### Using the social_login_with_http_info variant

This returns an Array which contains the response data (`nil` in this case), status code and headers.

> <Array(nil, Integer, Hash)> social_login_with_http_info(org_id, provider)

```ruby
begin
  # Start social / enterprise identity-provider login
  data, status_code, headers = api_instance.social_login_with_http_info(org_id, provider)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => nil
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->social_login_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **provider** | **String** |  |  |

### Return type

nil (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined


## submit_authorization

> String submit_authorization(org_id)

OAuth 2.1 / OIDC authorization endpoint (form submission)

Same as GET; also receives the consent form submission. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 

begin
  # OAuth 2.1 / OIDC authorization endpoint (form submission)
  result = api_instance.submit_authorization(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->submit_authorization: #{e}"
end
```

#### Using the submit_authorization_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(String, Integer, Hash)> submit_authorization_with_http_info(org_id)

```ruby
begin
  # OAuth 2.1 / OIDC authorization endpoint (form submission)
  data, status_code, headers = api_instance.submit_authorization_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => String
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->submit_authorization_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/html


## submit_device_verification

> String submit_device_verification(org_id)

Submit device verification

Browser form submission: code entry, or the approve / deny decision for a device. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 

begin
  # Submit device verification
  result = api_instance.submit_device_verification(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->submit_device_verification: #{e}"
end
```

#### Using the submit_device_verification_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(String, Integer, Hash)> submit_device_verification_with_http_info(org_id)

```ruby
begin
  # Submit device verification
  data, status_code, headers = api_instance.submit_device_verification_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => String
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->submit_device_verification_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/html


## submit_login_json

> <SubmitLoginJsonResponse> submit_login_json(org_id, submit_login_json_request)

Programmatic (JSON) login for the authorization flow

Establishes the end-user browser session from JSON credentials so a following /oauth/authorize request issues a code without showing the hosted login page. Deliberately mints no tokens. Only accepted from trusted origins.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
submit_login_json_request = LumoAuthApiClient::SubmitLoginJsonRequest.new({email: 'email_example', password: 'password_example'}) # SubmitLoginJsonRequest | 

begin
  # Programmatic (JSON) login for the authorization flow
  result = api_instance.submit_login_json(org_id, submit_login_json_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->submit_login_json: #{e}"
end
```

#### Using the submit_login_json_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<SubmitLoginJsonResponse>, Integer, Hash)> submit_login_json_with_http_info(org_id, submit_login_json_request)

```ruby
begin
  # Programmatic (JSON) login for the authorization flow
  data, status_code, headers = api_instance.submit_login_json_with_http_info(org_id, submit_login_json_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <SubmitLoginJsonResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->submit_login_json_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **submit_login_json_request** | [**SubmitLoginJsonRequest**](SubmitLoginJsonRequest.md) |  |  |

### Return type

[**SubmitLoginJsonResponse**](SubmitLoginJsonResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## submit_org_selection

> String submit_org_selection(org_id)

Submit organization selection

Stores the chosen organization in the session and resumes the pending authorization request. Not a JSON API.

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 

begin
  # Submit organization selection
  result = api_instance.submit_org_selection(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->submit_org_selection: #{e}"
end
```

#### Using the submit_org_selection_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(String, Integer, Hash)> submit_org_selection_with_http_info(org_id)

```ruby
begin
  # Submit organization selection
  data, status_code, headers = api_instance.submit_org_selection_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => String
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->submit_org_selection_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

**String**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/html


## token

> <TokenResponse> token(org_id, grant_type, opts)

OAuth 2.1 token endpoint

<<<<<<< HEAD
Issues tokens for authorization_code, refresh_token, client_credentials, urn:ietf:params:oauth:grant-type:token-exchange (RFC 8693, with the ID-JAG, Txn-Token and Workload Authorization Grant profiles), urn:ietf:params:oauth:grant-type:jwt-bearer (RFC 7523: ID-JAG redemption by an authenticated client, or a Workload Authorization Grant of a registered workload identity provider, which needs no client authentication), urn:openid:params:grant-type:ciba and urn:ietf:params:oauth:grant-type:device_code. An agent that started a CIBA request with its own credential sends that credential as the bearer token when it collects the answer, with no client authentication. Accepts application/x-www-form-urlencoded or JSON bodies.
=======
Issues tokens for authorization_code, refresh_token, client_credentials, urn:ietf:params:oauth:grant-type:token-exchange (RFC 8693, with the ID-JAG, Txn-Token and Workload Authorization Grant profiles), urn:ietf:params:oauth:grant-type:jwt-bearer (RFC 7523: ID-JAG redemption by an authenticated client, or a Workload Authorization Grant of a registered workload identity provider, which needs no client authentication), urn:openid:params:grant-type:ciba and urn:ietf:params:oauth:grant-type:device_code. Accepts application/x-www-form-urlencoded or JSON bodies.
>>>>>>> 62a00dcbefb61234c41f8c1bc6bb8fdae827fdc4

### Examples

```ruby
require 'time'
require 'lumoauth_api_client'
# setup authorization
LumoAuthApiClient.configure do |config|
  # Configure HTTP basic authorization: ClientAuth
  config.username = 'YOUR USERNAME'
  config.password = 'YOUR PASSWORD'
end

api_instance = LumoAuthApiClient::OAuthApi.new
org_id = 'org_id_example' # String | 
grant_type = 'grant_type_example' # String | 
opts = {
  code: 'code_example', # String | 
  redirect_uri: 'redirect_uri_example', # String | 
  code_verifier: 'code_verifier_example', # String | 
  refresh_token: 'refresh_token_example', # String | 
  device_code: 'device_code_example', # String | 
  auth_req_id: 'auth_req_id_example', # String | CIBA: the auth_req_id that the backchannel authentication endpoint returned.
  scope: 'scope_example', # String | 
  resource: 'resource_example', # String | RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists.
  authorization_details: 'authorization_details_example', # String | RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details.
  subject_token: 'subject_token_example', # String | Token exchange (RFC 8693)
  subject_token_type: 'subject_token_type_example', # String | 
  actor_token: 'actor_token_example', # String | 
  actor_token_type: 'actor_token_type_example', # String | 
  requested_token_type: 'requested_token_type_example', # String | Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience.
  audience: 'audience_example', # String | Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for.
  assertion: 'assertion_example', # String | JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt)
  client_id: 'client_id_example', # String | Required for a public client; a confidential client may authenticate with HTTP Basic instead.
  client_secret: 'client_secret_example', # String | client_secret_post
  client_assertion_type: 'client_assertion_type_example', # String | 
  client_assertion: 'client_assertion_example' # String | private_key_jwt (RFC 7523)
}

begin
  # OAuth 2.1 token endpoint
  result = api_instance.token(org_id, grant_type, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->token: #{e}"
end
```

#### Using the token_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<TokenResponse>, Integer, Hash)> token_with_http_info(org_id, grant_type, opts)

```ruby
begin
  # OAuth 2.1 token endpoint
  data, status_code, headers = api_instance.token_with_http_info(org_id, grant_type, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <TokenResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling OAuthApi->token_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **grant_type** | **String** |  |  |
| **code** | **String** |  | [optional] |
| **redirect_uri** | **String** |  | [optional] |
| **code_verifier** | **String** |  | [optional] |
| **refresh_token** | **String** |  | [optional] |
| **device_code** | **String** |  | [optional] |
| **auth_req_id** | **String** | CIBA: the auth_req_id that the backchannel authentication endpoint returned. | [optional] |
| **scope** | **String** |  | [optional] |
| **resource** | **String** | RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists. | [optional] |
| **authorization_details** | **String** | RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details. | [optional] |
| **subject_token** | **String** | Token exchange (RFC 8693) | [optional] |
| **subject_token_type** | **String** |  | [optional] |
| **actor_token** | **String** |  | [optional] |
| **actor_token_type** | **String** |  | [optional] |
| **requested_token_type** | **String** | Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience. | [optional] |
| **audience** | **String** | Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for. | [optional] |
| **assertion** | **String** | JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt) | [optional] |
| **client_id** | **String** | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] |
| **client_secret** | **String** | client_secret_post | [optional] |
| **client_assertion_type** | **String** |  | [optional] |
| **client_assertion** | **String** | private_key_jwt (RFC 7523) | [optional] |

### Return type

[**TokenResponse**](TokenResponse.md)

### Authorization

[ClientAuth](../README.md#ClientAuth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

