# LumoAuthApiClient::AdminOAuthClientsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**admin_clients_cimd_check**](AdminOAuthClientsApi.md#admin_clients_cimd_check) | **POST** /orgs/{orgId}/api/v1/admin/clients/cimd/check | Check a Client ID Metadata Document |
| [**admin_clients_get_branding**](AdminOAuthClientsApi.md#admin_clients_get_branding) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Get an OAuth client&#39;s login and consent page branding |
| [**create_authorization_details_type**](AdminOAuthClientsApi.md#create_authorization_details_type) | **POST** /orgs/{orgId}/api/v1/admin/authorization-details-types | Create an authorization details type |
| [**create_client**](AdminOAuthClientsApi.md#create_client) | **POST** /orgs/{orgId}/api/v1/admin/clients | Create an OAuth client |
| [**delete_authorization_details_type**](AdminOAuthClientsApi.md#delete_authorization_details_type) | **DELETE** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Delete an authorization details type |
| [**delete_client**](AdminOAuthClientsApi.md#delete_client) | **DELETE** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Delete an OAuth client |
| [**disable_client**](AdminOAuthClientsApi.md#disable_client) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/disable | Disable an OAuth client |
| [**enable_client**](AdminOAuthClientsApi.md#enable_client) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/enable | Enable an OAuth client |
| [**get_authorization_details_type**](AdminOAuthClientsApi.md#get_authorization_details_type) | **GET** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Get an authorization details type |
| [**get_client**](AdminOAuthClientsApi.md#get_client) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Get an OAuth client |
| [**list_authorization_details_types**](AdminOAuthClientsApi.md#list_authorization_details_types) | **GET** /orgs/{orgId}/api/v1/admin/authorization-details-types | List the organization&#39;s authorization details types |
| [**list_client_scopes**](AdminOAuthClientsApi.md#list_client_scopes) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | List the scopes granted to an OAuth client |
| [**list_clients**](AdminOAuthClientsApi.md#list_clients) | **GET** /orgs/{orgId}/api/v1/admin/clients | List OAuth clients |
| [**patch_admin_clients_update_branding**](AdminOAuthClientsApi.md#patch_admin_clients_update_branding) | **PATCH** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Change keys of an OAuth client&#39;s login and/or consent page branding |
| [**patch_client**](AdminOAuthClientsApi.md#patch_client) | **PATCH** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client |
| [**put_admin_clients_update_branding**](AdminOAuthClientsApi.md#put_admin_clients_update_branding) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Replace an OAuth client&#39;s login and/or consent page branding |
| [**rotate_client_secret**](AdminOAuthClientsApi.md#rotate_client_secret) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/rotate-secret | Rotate an OAuth client secret |
| [**set_client_scopes**](AdminOAuthClientsApi.md#set_client_scopes) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | Replace the scopes granted to an OAuth client |
| [**update_authorization_details_type**](AdminOAuthClientsApi.md#update_authorization_details_type) | **PATCH** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Update an authorization details type (only the fields that are sent change; type cannot change) |
| [**update_client**](AdminOAuthClientsApi.md#update_client) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client (same as PATCH: only the fields that are sent change) |


## admin_clients_cimd_check

> <AdminClientsCimdCheckResponse> admin_clients_cimd_check(org_id, admin_clients_cimd_check_request)

Check a Client ID Metadata Document

Fetches and validates the metadata document at `client_id` exactly as the authorization server does (SSRF guard, domain allow-list, size and content-type limits, schema rules) and returns the effective client: redirect URIs, grant types and scopes after the organization policy is applied, plus what the document asked for that was dropped. Works even while CIMD is switched off for the organization (`enabled: false`), so a document can be validated before the switch is flipped. Nothing is registered or stored. `refresh: true` discards the cached copy first.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
admin_clients_cimd_check_request = LumoAuthApiClient::AdminClientsCimdCheckRequest.new({client_id: 'https://client.example.com/oauth/metadata.json'}) # AdminClientsCimdCheckRequest | 

begin
  # Check a Client ID Metadata Document
  result = api_instance.admin_clients_cimd_check(org_id, admin_clients_cimd_check_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->admin_clients_cimd_check: #{e}"
end
```

#### Using the admin_clients_cimd_check_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminClientsCimdCheckResponse>, Integer, Hash)> admin_clients_cimd_check_with_http_info(org_id, admin_clients_cimd_check_request)

```ruby
begin
  # Check a Client ID Metadata Document
  data, status_code, headers = api_instance.admin_clients_cimd_check_with_http_info(org_id, admin_clients_cimd_check_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminClientsCimdCheckResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->admin_clients_cimd_check_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_clients_cimd_check_request** | [**AdminClientsCimdCheckRequest**](AdminClientsCimdCheckRequest.md) |  |  |

### Return type

[**AdminClientsCimdCheckResponse**](AdminClientsCimdCheckResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_clients_get_branding

> <AdminClientsGetBrandingResponse> admin_clients_get_branding(org_id, client_id)

Get an OAuth client's login and consent page branding

Needs `branding.view` and `clients.view`. Login settings use the same keys as the organization branding settings (GET /settings/branding); a missing or null value means \"same as the organization\".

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # Get an OAuth client's login and consent page branding
  result = api_instance.admin_clients_get_branding(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->admin_clients_get_branding: #{e}"
end
```

#### Using the admin_clients_get_branding_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminClientsGetBrandingResponse>, Integer, Hash)> admin_clients_get_branding_with_http_info(org_id, client_id)

```ruby
begin
  # Get an OAuth client's login and consent page branding
  data, status_code, headers = api_instance.admin_clients_get_branding_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminClientsGetBrandingResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->admin_clients_get_branding_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**AdminClientsGetBrandingResponse**](AdminClientsGetBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## create_authorization_details_type

> <CreateAuthorizationDetailsTypeResponse> create_authorization_details_type(org_id, authorization_details_type_write)

Create an authorization details type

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
authorization_details_type_write = LumoAuthApiClient::AuthorizationDetailsTypeWrite.new # AuthorizationDetailsTypeWrite | 

begin
  # Create an authorization details type
  result = api_instance.create_authorization_details_type(org_id, authorization_details_type_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->create_authorization_details_type: #{e}"
end
```

#### Using the create_authorization_details_type_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<CreateAuthorizationDetailsTypeResponse>, Integer, Hash)> create_authorization_details_type_with_http_info(org_id, authorization_details_type_write)

```ruby
begin
  # Create an authorization details type
  data, status_code, headers = api_instance.create_authorization_details_type_with_http_info(org_id, authorization_details_type_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <CreateAuthorizationDetailsTypeResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->create_authorization_details_type_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **authorization_details_type_write** | [**AuthorizationDetailsTypeWrite**](AuthorizationDetailsTypeWrite.md) |  |  |

### Return type

[**CreateAuthorizationDetailsTypeResponse**](CreateAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## create_client

> <CreateClientResponse> create_client(org_id, o_auth_client_write)

Create an OAuth client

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
o_auth_client_write = LumoAuthApiClient::OAuthClientWrite.new # OAuthClientWrite | 

begin
  # Create an OAuth client
  result = api_instance.create_client(org_id, o_auth_client_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->create_client: #{e}"
end
```

#### Using the create_client_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<CreateClientResponse>, Integer, Hash)> create_client_with_http_info(org_id, o_auth_client_write)

```ruby
begin
  # Create an OAuth client
  data, status_code, headers = api_instance.create_client_with_http_info(org_id, o_auth_client_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <CreateClientResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->create_client_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **o_auth_client_write** | [**OAuthClientWrite**](OAuthClientWrite.md) |  |  |

### Return type

[**CreateClientResponse**](CreateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## delete_authorization_details_type

> <MessageResponse> delete_authorization_details_type(org_id, type_id)

Delete an authorization details type

Takes the type off every application of the organization. Tokens already issued keep their details until they expire; refreshed tokens no longer carry details of this type.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
type_id = 'type_id_example' # String | 

begin
  # Delete an authorization details type
  result = api_instance.delete_authorization_details_type(org_id, type_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->delete_authorization_details_type: #{e}"
end
```

#### Using the delete_authorization_details_type_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> delete_authorization_details_type_with_http_info(org_id, type_id)

```ruby
begin
  # Delete an authorization details type
  data, status_code, headers = api_instance.delete_authorization_details_type_with_http_info(org_id, type_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->delete_authorization_details_type_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **type_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## delete_client

> <MessageResponse> delete_client(org_id, client_id)

Delete an OAuth client

Deletes a registered client and revokes its tokens. A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403. A client that registered itself (an external client from a Client ID Metadata Document, or a connection to the LumoAuth MCP server) is never deleted (409): disable it to refuse it in the organization.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # Delete an OAuth client
  result = api_instance.delete_client(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->delete_client: #{e}"
end
```

#### Using the delete_client_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> delete_client_with_http_info(org_id, client_id)

```ruby
begin
  # Delete an OAuth client
  data, status_code, headers = api_instance.delete_client_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->delete_client_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## disable_client

> <EnableClientResponse> disable_client(org_id, client_id)

Disable an OAuth client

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # Disable an OAuth client
  result = api_instance.disable_client(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->disable_client: #{e}"
end
```

#### Using the disable_client_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<EnableClientResponse>, Integer, Hash)> disable_client_with_http_info(org_id, client_id)

```ruby
begin
  # Disable an OAuth client
  data, status_code, headers = api_instance.disable_client_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <EnableClientResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->disable_client_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**EnableClientResponse**](EnableClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## enable_client

> <EnableClientResponse> enable_client(org_id, client_id)

Enable an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # Enable an OAuth client
  result = api_instance.enable_client(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->enable_client: #{e}"
end
```

#### Using the enable_client_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<EnableClientResponse>, Integer, Hash)> enable_client_with_http_info(org_id, client_id)

```ruby
begin
  # Enable an OAuth client
  data, status_code, headers = api_instance.enable_client_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <EnableClientResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->enable_client_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**EnableClientResponse**](EnableClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_authorization_details_type

> <GetAuthorizationDetailsTypeResponse> get_authorization_details_type(org_id, type_id)

Get an authorization details type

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
type_id = 'type_id_example' # String | 

begin
  # Get an authorization details type
  result = api_instance.get_authorization_details_type(org_id, type_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->get_authorization_details_type: #{e}"
end
```

#### Using the get_authorization_details_type_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetAuthorizationDetailsTypeResponse>, Integer, Hash)> get_authorization_details_type_with_http_info(org_id, type_id)

```ruby
begin
  # Get an authorization details type
  data, status_code, headers = api_instance.get_authorization_details_type_with_http_info(org_id, type_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetAuthorizationDetailsTypeResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->get_authorization_details_type_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **type_id** | **String** |  |  |

### Return type

[**GetAuthorizationDetailsTypeResponse**](GetAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## get_client

> <GetClientResponse> get_client(org_id, client_id)

Get an OAuth client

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # Get an OAuth client
  result = api_instance.get_client(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->get_client: #{e}"
end
```

#### Using the get_client_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<GetClientResponse>, Integer, Hash)> get_client_with_http_info(org_id, client_id)

```ruby
begin
  # Get an OAuth client
  data, status_code, headers = api_instance.get_client_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <GetClientResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->get_client_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**GetClientResponse**](GetClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## list_authorization_details_types

> <ListAuthorizationDetailsTypesResponse> list_authorization_details_types(org_id)

List the organization's authorization details types

The RFC 9396 authorization details types that the organization's applications may request in a user sign-in (authorization_details). Discovery lists their identifiers as authorization_details_types_supported.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 

begin
  # List the organization's authorization details types
  result = api_instance.list_authorization_details_types(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->list_authorization_details_types: #{e}"
end
```

#### Using the list_authorization_details_types_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<ListAuthorizationDetailsTypesResponse>, Integer, Hash)> list_authorization_details_types_with_http_info(org_id)

```ruby
begin
  # List the organization's authorization details types
  data, status_code, headers = api_instance.list_authorization_details_types_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <ListAuthorizationDetailsTypesResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->list_authorization_details_types_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**ListAuthorizationDetailsTypesResponse**](ListAuthorizationDetailsTypesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## list_client_scopes

> <ListClientScopesResponse> list_client_scopes(org_id, client_id)

List the scopes granted to an OAuth client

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # List the scopes granted to an OAuth client
  result = api_instance.list_client_scopes(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->list_client_scopes: #{e}"
end
```

#### Using the list_client_scopes_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<ListClientScopesResponse>, Integer, Hash)> list_client_scopes_with_http_info(org_id, client_id)

```ruby
begin
  # List the scopes granted to an OAuth client
  data, status_code, headers = api_instance.list_client_scopes_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <ListClientScopesResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->list_client_scopes_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**ListClientScopesResponse**](ListClientScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## list_clients

> <ListClientsResponse> list_clients(org_id, opts)

List OAuth clients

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
opts = {
  page: 56, # Integer | Page number.
  limit: 56, # Integer | Clients per page (1 to 100).
  search: 'search_example', # String | Clients whose name or client ID contains this text (case-sensitive).
  is_public: true # Boolean | Only public (`true`) or only confidential (`false`) clients.
}

begin
  # List OAuth clients
  result = api_instance.list_clients(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->list_clients: #{e}"
end
```

#### Using the list_clients_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<ListClientsResponse>, Integer, Hash)> list_clients_with_http_info(org_id, opts)

```ruby
begin
  # List OAuth clients
  data, status_code, headers = api_instance.list_clients_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <ListClientsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->list_clients_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **page** | **Integer** | Page number. | [optional][default to 1] |
| **limit** | **Integer** | Clients per page (1 to 100). | [optional][default to 25] |
| **search** | **String** | Clients whose name or client ID contains this text (case-sensitive). | [optional] |
| **is_public** | **Boolean** | Only public (&#x60;true&#x60;) or only confidential (&#x60;false&#x60;) clients. | [optional] |

### Return type

[**ListClientsResponse**](ListClientsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## patch_admin_clients_update_branding

> <PatchAdminClientsUpdateBrandingResponse> patch_admin_clients_update_branding(org_id, client_id, opts)

Change keys of an OAuth client's login and/or consent page branding

Needs `branding.edit` and `clients.edit`, as the Branding tab of the application in the portal does.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 
opts = {
  admin_clients_get_branding_response_data: LumoAuthApiClient::AdminClientsGetBrandingResponseData.new # AdminClientsGetBrandingResponseData | 
}

begin
  # Change keys of an OAuth client's login and/or consent page branding
  result = api_instance.patch_admin_clients_update_branding(org_id, client_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->patch_admin_clients_update_branding: #{e}"
end
```

#### Using the patch_admin_clients_update_branding_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<PatchAdminClientsUpdateBrandingResponse>, Integer, Hash)> patch_admin_clients_update_branding_with_http_info(org_id, client_id, opts)

```ruby
begin
  # Change keys of an OAuth client's login and/or consent page branding
  data, status_code, headers = api_instance.patch_admin_clients_update_branding_with_http_info(org_id, client_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <PatchAdminClientsUpdateBrandingResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->patch_admin_clients_update_branding_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |
| **admin_clients_get_branding_response_data** | [**AdminClientsGetBrandingResponseData**](AdminClientsGetBrandingResponseData.md) |  | [optional] |

### Return type

[**PatchAdminClientsUpdateBrandingResponse**](PatchAdminClientsUpdateBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## patch_client

> <UpdateClientResponse> patch_client(org_id, client_id, o_auth_client_write)

Update an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 
o_auth_client_write = LumoAuthApiClient::OAuthClientWrite.new # OAuthClientWrite | 

begin
  # Update an OAuth client
  result = api_instance.patch_client(org_id, client_id, o_auth_client_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->patch_client: #{e}"
end
```

#### Using the patch_client_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<UpdateClientResponse>, Integer, Hash)> patch_client_with_http_info(org_id, client_id, o_auth_client_write)

```ruby
begin
  # Update an OAuth client
  data, status_code, headers = api_instance.patch_client_with_http_info(org_id, client_id, o_auth_client_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <UpdateClientResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->patch_client_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |
| **o_auth_client_write** | [**OAuthClientWrite**](OAuthClientWrite.md) |  |  |

### Return type

[**UpdateClientResponse**](UpdateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## put_admin_clients_update_branding

> <PutAdminClientsUpdateBrandingResponse> put_admin_clients_update_branding(org_id, client_id, opts)

Replace an OAuth client's login and/or consent page branding

Needs `branding.edit` and `clients.edit`, as the Branding tab of the application in the portal does.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 
opts = {
  put_admin_clients_update_branding_request: LumoAuthApiClient::PutAdminClientsUpdateBrandingRequest.new # PutAdminClientsUpdateBrandingRequest | 
}

begin
  # Replace an OAuth client's login and/or consent page branding
  result = api_instance.put_admin_clients_update_branding(org_id, client_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->put_admin_clients_update_branding: #{e}"
end
```

#### Using the put_admin_clients_update_branding_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<PutAdminClientsUpdateBrandingResponse>, Integer, Hash)> put_admin_clients_update_branding_with_http_info(org_id, client_id, opts)

```ruby
begin
  # Replace an OAuth client's login and/or consent page branding
  data, status_code, headers = api_instance.put_admin_clients_update_branding_with_http_info(org_id, client_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <PutAdminClientsUpdateBrandingResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->put_admin_clients_update_branding_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |
| **put_admin_clients_update_branding_request** | [**PutAdminClientsUpdateBrandingRequest**](PutAdminClientsUpdateBrandingRequest.md) |  | [optional] |

### Return type

[**PutAdminClientsUpdateBrandingResponse**](PutAdminClientsUpdateBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## rotate_client_secret

> <RotateClientSecretResponse> rotate_client_secret(org_id, client_id)

Rotate an OAuth client secret

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # Rotate an OAuth client secret
  result = api_instance.rotate_client_secret(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->rotate_client_secret: #{e}"
end
```

#### Using the rotate_client_secret_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<RotateClientSecretResponse>, Integer, Hash)> rotate_client_secret_with_http_info(org_id, client_id)

```ruby
begin
  # Rotate an OAuth client secret
  data, status_code, headers = api_instance.rotate_client_secret_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <RotateClientSecretResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->rotate_client_secret_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**RotateClientSecretResponse**](RotateClientSecretResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## set_client_scopes

> <SetClientScopesResponse> set_client_scopes(org_id, client_id, set_client_scopes_request)

Replace the scopes granted to an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403. Adding such a scope needs the same standing.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 
set_client_scopes_request = LumoAuthApiClient::SetClientScopesRequest.new({scopes: ['scopes_example']}) # SetClientScopesRequest | 

begin
  # Replace the scopes granted to an OAuth client
  result = api_instance.set_client_scopes(org_id, client_id, set_client_scopes_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->set_client_scopes: #{e}"
end
```

#### Using the set_client_scopes_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<SetClientScopesResponse>, Integer, Hash)> set_client_scopes_with_http_info(org_id, client_id, set_client_scopes_request)

```ruby
begin
  # Replace the scopes granted to an OAuth client
  data, status_code, headers = api_instance.set_client_scopes_with_http_info(org_id, client_id, set_client_scopes_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <SetClientScopesResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->set_client_scopes_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |
| **set_client_scopes_request** | [**SetClientScopesRequest**](SetClientScopesRequest.md) |  |  |

### Return type

[**SetClientScopesResponse**](SetClientScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## update_authorization_details_type

> <CreateAuthorizationDetailsTypeResponse> update_authorization_details_type(org_id, type_id, authorization_details_type_write)

Update an authorization details type (only the fields that are sent change; type cannot change)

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
type_id = 'type_id_example' # String | 
authorization_details_type_write = LumoAuthApiClient::AuthorizationDetailsTypeWrite.new # AuthorizationDetailsTypeWrite | 

begin
  # Update an authorization details type (only the fields that are sent change; type cannot change)
  result = api_instance.update_authorization_details_type(org_id, type_id, authorization_details_type_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->update_authorization_details_type: #{e}"
end
```

#### Using the update_authorization_details_type_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<CreateAuthorizationDetailsTypeResponse>, Integer, Hash)> update_authorization_details_type_with_http_info(org_id, type_id, authorization_details_type_write)

```ruby
begin
  # Update an authorization details type (only the fields that are sent change; type cannot change)
  data, status_code, headers = api_instance.update_authorization_details_type_with_http_info(org_id, type_id, authorization_details_type_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <CreateAuthorizationDetailsTypeResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->update_authorization_details_type_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **type_id** | **String** |  |  |
| **authorization_details_type_write** | [**AuthorizationDetailsTypeWrite**](AuthorizationDetailsTypeWrite.md) |  |  |

### Return type

[**CreateAuthorizationDetailsTypeResponse**](CreateAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## update_client

> <UpdateClientResponse> update_client(org_id, client_id, o_auth_client_write)

Update an OAuth client (same as PATCH: only the fields that are sent change)

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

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

api_instance = LumoAuthApiClient::AdminOAuthClientsApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 
o_auth_client_write = LumoAuthApiClient::OAuthClientWrite.new # OAuthClientWrite | 

begin
  # Update an OAuth client (same as PATCH: only the fields that are sent change)
  result = api_instance.update_client(org_id, client_id, o_auth_client_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->update_client: #{e}"
end
```

#### Using the update_client_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<UpdateClientResponse>, Integer, Hash)> update_client_with_http_info(org_id, client_id, o_auth_client_write)

```ruby
begin
  # Update an OAuth client (same as PATCH: only the fields that are sent change)
  data, status_code, headers = api_instance.update_client_with_http_info(org_id, client_id, o_auth_client_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <UpdateClientResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminOAuthClientsApi->update_client_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |
| **o_auth_client_write** | [**OAuthClientWrite**](OAuthClientWrite.md) |  |  |

### Return type

[**UpdateClientResponse**](UpdateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

