# LumoAuthApiClient::AdminCrossAppAccessApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**admin_cross_app_access_client_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_client_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client |
| [**admin_cross_app_access_client_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_client_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change) |
| [**admin_cross_app_access_issuers_create**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_create) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access |
| [**admin_cross_app_access_issuers_delete**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access |
| [**admin_cross_app_access_issuers_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access |
| [**admin_cross_app_access_issuers_list**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_list) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access |
| [**admin_cross_app_access_issuers_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change) |
| [**admin_cross_app_access_policies_create**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_create) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy |
| [**admin_cross_app_access_policies_delete**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy |
| [**admin_cross_app_access_policies_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy |
| [**admin_cross_app_access_policies_list**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_list) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies |
| [**admin_cross_app_access_policies_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change) |


## admin_cross_app_access_client_get

> <AdminCrossAppAccessClientGetResponse> admin_cross_app_access_client_get(org_id, client_id)

Get the Cross App Access flags of an OAuth client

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 

begin
  # Get the Cross App Access flags of an OAuth client
  result = api_instance.admin_cross_app_access_client_get(org_id, client_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_client_get: #{e}"
end
```

#### Using the admin_cross_app_access_client_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessClientGetResponse>, Integer, Hash)> admin_cross_app_access_client_get_with_http_info(org_id, client_id)

```ruby
begin
  # Get the Cross App Access flags of an OAuth client
  data, status_code, headers = api_instance.admin_cross_app_access_client_get_with_http_info(org_id, client_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessClientGetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_client_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |

### Return type

[**AdminCrossAppAccessClientGetResponse**](AdminCrossAppAccessClientGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_cross_app_access_client_update

> <AdminCrossAppAccessClientUpdateResponse> admin_cross_app_access_client_update(org_id, client_id, cross_app_access_client_write)

Set the Cross App Access flags of an OAuth client (only the fields that are sent change)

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
client_id = 'client_id_example' # String | 
cross_app_access_client_write = LumoAuthApiClient::CrossAppAccessClientWrite.new # CrossAppAccessClientWrite | 

begin
  # Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
  result = api_instance.admin_cross_app_access_client_update(org_id, client_id, cross_app_access_client_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_client_update: #{e}"
end
```

#### Using the admin_cross_app_access_client_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessClientUpdateResponse>, Integer, Hash)> admin_cross_app_access_client_update_with_http_info(org_id, client_id, cross_app_access_client_write)

```ruby
begin
  # Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
  data, status_code, headers = api_instance.admin_cross_app_access_client_update_with_http_info(org_id, client_id, cross_app_access_client_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessClientUpdateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_client_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **client_id** | **String** |  |  |
| **cross_app_access_client_write** | [**CrossAppAccessClientWrite**](CrossAppAccessClientWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessClientUpdateResponse**](AdminCrossAppAccessClientUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_cross_app_access_issuers_create

> <AdminCrossAppAccessIssuersCreateResponse> admin_cross_app_access_issuers_create(org_id, cross_app_access_issuer_write)

Register a trusted issuer of Cross App Access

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
cross_app_access_issuer_write = LumoAuthApiClient::CrossAppAccessIssuerWrite.new # CrossAppAccessIssuerWrite | 

begin
  # Register a trusted issuer of Cross App Access
  result = api_instance.admin_cross_app_access_issuers_create(org_id, cross_app_access_issuer_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_create: #{e}"
end
```

#### Using the admin_cross_app_access_issuers_create_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessIssuersCreateResponse>, Integer, Hash)> admin_cross_app_access_issuers_create_with_http_info(org_id, cross_app_access_issuer_write)

```ruby
begin
  # Register a trusted issuer of Cross App Access
  data, status_code, headers = api_instance.admin_cross_app_access_issuers_create_with_http_info(org_id, cross_app_access_issuer_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessIssuersCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_create_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **cross_app_access_issuer_write** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_cross_app_access_issuers_delete

> <MessageResponse> admin_cross_app_access_issuers_delete(org_id, issuer_id)

Remove a trusted issuer of Cross App Access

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
issuer_id = 'issuer_id_example' # String | 

begin
  # Remove a trusted issuer of Cross App Access
  result = api_instance.admin_cross_app_access_issuers_delete(org_id, issuer_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_delete: #{e}"
end
```

#### Using the admin_cross_app_access_issuers_delete_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_cross_app_access_issuers_delete_with_http_info(org_id, issuer_id)

```ruby
begin
  # Remove a trusted issuer of Cross App Access
  data, status_code, headers = api_instance.admin_cross_app_access_issuers_delete_with_http_info(org_id, issuer_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_delete_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **issuer_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_cross_app_access_issuers_get

> <AdminCrossAppAccessIssuersGetResponse> admin_cross_app_access_issuers_get(org_id, issuer_id)

Get a trusted issuer of Cross App Access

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
issuer_id = 'issuer_id_example' # String | 

begin
  # Get a trusted issuer of Cross App Access
  result = api_instance.admin_cross_app_access_issuers_get(org_id, issuer_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_get: #{e}"
end
```

#### Using the admin_cross_app_access_issuers_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessIssuersGetResponse>, Integer, Hash)> admin_cross_app_access_issuers_get_with_http_info(org_id, issuer_id)

```ruby
begin
  # Get a trusted issuer of Cross App Access
  data, status_code, headers = api_instance.admin_cross_app_access_issuers_get_with_http_info(org_id, issuer_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessIssuersGetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **issuer_id** | **String** |  |  |

### Return type

[**AdminCrossAppAccessIssuersGetResponse**](AdminCrossAppAccessIssuersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_cross_app_access_issuers_list

> <AdminCrossAppAccessIssuersListResponse> admin_cross_app_access_issuers_list(org_id)

List the trusted issuers of Cross App Access

The external identity providers whose identity assertions the organization accepts, newest first.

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 

begin
  # List the trusted issuers of Cross App Access
  result = api_instance.admin_cross_app_access_issuers_list(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_list: #{e}"
end
```

#### Using the admin_cross_app_access_issuers_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessIssuersListResponse>, Integer, Hash)> admin_cross_app_access_issuers_list_with_http_info(org_id)

```ruby
begin
  # List the trusted issuers of Cross App Access
  data, status_code, headers = api_instance.admin_cross_app_access_issuers_list_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessIssuersListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AdminCrossAppAccessIssuersListResponse**](AdminCrossAppAccessIssuersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_cross_app_access_issuers_update

> <AdminCrossAppAccessIssuersCreateResponse> admin_cross_app_access_issuers_update(org_id, issuer_id, cross_app_access_issuer_write)

Update a trusted issuer of Cross App Access (only the fields that are sent change)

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
issuer_id = 'issuer_id_example' # String | 
cross_app_access_issuer_write = LumoAuthApiClient::CrossAppAccessIssuerWrite.new # CrossAppAccessIssuerWrite | 

begin
  # Update a trusted issuer of Cross App Access (only the fields that are sent change)
  result = api_instance.admin_cross_app_access_issuers_update(org_id, issuer_id, cross_app_access_issuer_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_update: #{e}"
end
```

#### Using the admin_cross_app_access_issuers_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessIssuersCreateResponse>, Integer, Hash)> admin_cross_app_access_issuers_update_with_http_info(org_id, issuer_id, cross_app_access_issuer_write)

```ruby
begin
  # Update a trusted issuer of Cross App Access (only the fields that are sent change)
  data, status_code, headers = api_instance.admin_cross_app_access_issuers_update_with_http_info(org_id, issuer_id, cross_app_access_issuer_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessIssuersCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **issuer_id** | **String** |  |  |
| **cross_app_access_issuer_write** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_cross_app_access_policies_create

> <AdminCrossAppAccessPoliciesCreateResponse> admin_cross_app_access_policies_create(org_id, cross_app_access_policy_write)

Create a Cross App Access grant policy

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
cross_app_access_policy_write = LumoAuthApiClient::CrossAppAccessPolicyWrite.new # CrossAppAccessPolicyWrite | 

begin
  # Create a Cross App Access grant policy
  result = api_instance.admin_cross_app_access_policies_create(org_id, cross_app_access_policy_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_create: #{e}"
end
```

#### Using the admin_cross_app_access_policies_create_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessPoliciesCreateResponse>, Integer, Hash)> admin_cross_app_access_policies_create_with_http_info(org_id, cross_app_access_policy_write)

```ruby
begin
  # Create a Cross App Access grant policy
  data, status_code, headers = api_instance.admin_cross_app_access_policies_create_with_http_info(org_id, cross_app_access_policy_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessPoliciesCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_create_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **cross_app_access_policy_write** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_cross_app_access_policies_delete

> <MessageResponse> admin_cross_app_access_policies_delete(org_id, policy_id)

Delete a Cross App Access grant policy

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
policy_id = 'policy_id_example' # String | 

begin
  # Delete a Cross App Access grant policy
  result = api_instance.admin_cross_app_access_policies_delete(org_id, policy_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_delete: #{e}"
end
```

#### Using the admin_cross_app_access_policies_delete_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_cross_app_access_policies_delete_with_http_info(org_id, policy_id)

```ruby
begin
  # Delete a Cross App Access grant policy
  data, status_code, headers = api_instance.admin_cross_app_access_policies_delete_with_http_info(org_id, policy_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_delete_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **policy_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_cross_app_access_policies_get

> <AdminCrossAppAccessPoliciesGetResponse> admin_cross_app_access_policies_get(org_id, policy_id)

Get a Cross App Access grant policy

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
policy_id = 'policy_id_example' # String | 

begin
  # Get a Cross App Access grant policy
  result = api_instance.admin_cross_app_access_policies_get(org_id, policy_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_get: #{e}"
end
```

#### Using the admin_cross_app_access_policies_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessPoliciesGetResponse>, Integer, Hash)> admin_cross_app_access_policies_get_with_http_info(org_id, policy_id)

```ruby
begin
  # Get a Cross App Access grant policy
  data, status_code, headers = api_instance.admin_cross_app_access_policies_get_with_http_info(org_id, policy_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessPoliciesGetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **policy_id** | **String** |  |  |

### Return type

[**AdminCrossAppAccessPoliciesGetResponse**](AdminCrossAppAccessPoliciesGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_cross_app_access_policies_list

> <AdminCrossAppAccessPoliciesListResponse> admin_cross_app_access_policies_list(org_id)

List the Cross App Access grant policies

Which application may obtain identity assertions for which authorization server, newest first.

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 

begin
  # List the Cross App Access grant policies
  result = api_instance.admin_cross_app_access_policies_list(org_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_list: #{e}"
end
```

#### Using the admin_cross_app_access_policies_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessPoliciesListResponse>, Integer, Hash)> admin_cross_app_access_policies_list_with_http_info(org_id)

```ruby
begin
  # List the Cross App Access grant policies
  data, status_code, headers = api_instance.admin_cross_app_access_policies_list_with_http_info(org_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessPoliciesListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |

### Return type

[**AdminCrossAppAccessPoliciesListResponse**](AdminCrossAppAccessPoliciesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_cross_app_access_policies_update

> <AdminCrossAppAccessPoliciesCreateResponse> admin_cross_app_access_policies_update(org_id, policy_id, cross_app_access_policy_write)

Update a Cross App Access grant policy (only the fields that are sent change)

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

api_instance = LumoAuthApiClient::AdminCrossAppAccessApi.new
org_id = 'org_id_example' # String | 
policy_id = 'policy_id_example' # String | 
cross_app_access_policy_write = LumoAuthApiClient::CrossAppAccessPolicyWrite.new # CrossAppAccessPolicyWrite | 

begin
  # Update a Cross App Access grant policy (only the fields that are sent change)
  result = api_instance.admin_cross_app_access_policies_update(org_id, policy_id, cross_app_access_policy_write)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_update: #{e}"
end
```

#### Using the admin_cross_app_access_policies_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminCrossAppAccessPoliciesCreateResponse>, Integer, Hash)> admin_cross_app_access_policies_update_with_http_info(org_id, policy_id, cross_app_access_policy_write)

```ruby
begin
  # Update a Cross App Access grant policy (only the fields that are sent change)
  data, status_code, headers = api_instance.admin_cross_app_access_policies_update_with_http_info(org_id, policy_id, cross_app_access_policy_write)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminCrossAppAccessPoliciesCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **policy_id** | **String** |  |  |
| **cross_app_access_policy_write** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

