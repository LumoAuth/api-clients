# LumoAuthApiClient::AdminRolesApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**admin_roles_add_permissions**](AdminRolesApi.md#admin_roles_add_permissions) | **POST** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Add permission(s) to a role |
| [**admin_roles_add_user**](AdminRolesApi.md#admin_roles_add_user) | **POST** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users | Assign a user to a role |
| [**admin_roles_create**](AdminRolesApi.md#admin_roles_create) | **POST** /orgs/{orgId}/api/v1/admin/roles | Create a new role |
| [**admin_roles_delete**](AdminRolesApi.md#admin_roles_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Delete a role |
| [**admin_roles_get**](AdminRolesApi.md#admin_roles_get) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Get a single role by ID or slug |
| [**admin_roles_get_permissions**](AdminRolesApi.md#admin_roles_get_permissions) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Get role permissions |
| [**admin_roles_get_users**](AdminRolesApi.md#admin_roles_get_users) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users | Get users assigned to a role |
| [**admin_roles_list**](AdminRolesApi.md#admin_roles_list) | **GET** /orgs/{orgId}/api/v1/admin/roles | List all roles in the organization |
| [**admin_roles_remove_permission**](AdminRolesApi.md#admin_roles_remove_permission) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions/{permissionId} | Remove a permission from a role |
| [**admin_roles_remove_user**](AdminRolesApi.md#admin_roles_remove_user) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users/{userId} | Remove a user from a role |
| [**admin_roles_update_permissions**](AdminRolesApi.md#admin_roles_update_permissions) | **PUT** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Update role permissions (replaces all) |
| [**patch_admin_roles_update**](AdminRolesApi.md#patch_admin_roles_update) | **PATCH** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Update an existing role |
| [**put_admin_roles_update**](AdminRolesApi.md#put_admin_roles_update) | **PUT** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Update an existing role |


## admin_roles_add_permissions

> <MessageResponse> admin_roles_add_permissions(org_id, role_id, admin_roles_add_permissions_request)

Add permission(s) to a role

Needs `roles.assign-permissions` and `roles.edit`. Takes `permissionId` or a list `permissionIds`. Every id is judged before anything changes: an unknown id is 400 (`Unknown permission: <id>`), and a built-in permission that the caller does not hold is 403 (the organization's own permissions need nothing more). Either refusal adds nothing. A permission that the role already holds is left as it is. When the role starts to open the admin portal, each active holder that is not an administrator yet takes an admin seat; too few free seats refuse the whole request with 403 `plan_limit_reached`, and `requested` says how many seats it needs.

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 
admin_roles_add_permissions_request = LumoAuthApiClient::AdminRolesAddPermissionsRequest.new # AdminRolesAddPermissionsRequest | 

begin
  # Add permission(s) to a role
  result = api_instance.admin_roles_add_permissions(org_id, role_id, admin_roles_add_permissions_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_add_permissions: #{e}"
end
```

#### Using the admin_roles_add_permissions_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_roles_add_permissions_with_http_info(org_id, role_id, admin_roles_add_permissions_request)

```ruby
begin
  # Add permission(s) to a role
  data, status_code, headers = api_instance.admin_roles_add_permissions_with_http_info(org_id, role_id, admin_roles_add_permissions_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_add_permissions_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |
| **admin_roles_add_permissions_request** | [**AdminRolesAddPermissionsRequest**](AdminRolesAddPermissionsRequest.md) |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_roles_add_user

> <MessageResponse> admin_roles_add_user(org_id, role_id, admin_roles_add_user_request)

Assign a user to a role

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 
admin_roles_add_user_request = LumoAuthApiClient::AdminRolesAddUserRequest.new({user_id: 'user_id_example'}) # AdminRolesAddUserRequest | 

begin
  # Assign a user to a role
  result = api_instance.admin_roles_add_user(org_id, role_id, admin_roles_add_user_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_add_user: #{e}"
end
```

#### Using the admin_roles_add_user_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_roles_add_user_with_http_info(org_id, role_id, admin_roles_add_user_request)

```ruby
begin
  # Assign a user to a role
  data, status_code, headers = api_instance.admin_roles_add_user_with_http_info(org_id, role_id, admin_roles_add_user_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_add_user_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |
| **admin_roles_add_user_request** | [**AdminRolesAddUserRequest**](AdminRolesAddUserRequest.md) |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_roles_create

> <AdminRolesCreateResponse> admin_roles_create(org_id, admin_roles_create_request)

Create a new role

Optional `permissions` is a list of permission slugs. Giving it needs `roles.assign-permissions` as well as `roles.create`, and every built-in permission must be one that the caller holds (the organization's own permissions need nothing more); otherwise the answer is 403 and no role is created. An unknown slug is 400.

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
admin_roles_create_request = LumoAuthApiClient::AdminRolesCreateRequest.new({name: 'name_example'}) # AdminRolesCreateRequest | 

begin
  # Create a new role
  result = api_instance.admin_roles_create(org_id, admin_roles_create_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_create: #{e}"
end
```

#### Using the admin_roles_create_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminRolesCreateResponse>, Integer, Hash)> admin_roles_create_with_http_info(org_id, admin_roles_create_request)

```ruby
begin
  # Create a new role
  data, status_code, headers = api_instance.admin_roles_create_with_http_info(org_id, admin_roles_create_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminRolesCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_create_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_roles_create_request** | [**AdminRolesCreateRequest**](AdminRolesCreateRequest.md) |  |  |

### Return type

[**AdminRolesCreateResponse**](AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_roles_delete

> <MessageResponse> admin_roles_delete(org_id, role_id)

Delete a role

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 

begin
  # Delete a role
  result = api_instance.admin_roles_delete(org_id, role_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_delete: #{e}"
end
```

#### Using the admin_roles_delete_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_roles_delete_with_http_info(org_id, role_id)

```ruby
begin
  # Delete a role
  data, status_code, headers = api_instance.admin_roles_delete_with_http_info(org_id, role_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_delete_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_roles_get

> <AdminRolesGetResponse> admin_roles_get(org_id, role_id)

Get a single role by ID or slug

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 

begin
  # Get a single role by ID or slug
  result = api_instance.admin_roles_get(org_id, role_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_get: #{e}"
end
```

#### Using the admin_roles_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminRolesGetResponse>, Integer, Hash)> admin_roles_get_with_http_info(org_id, role_id)

```ruby
begin
  # Get a single role by ID or slug
  data, status_code, headers = api_instance.admin_roles_get_with_http_info(org_id, role_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminRolesGetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |

### Return type

[**AdminRolesGetResponse**](AdminRolesGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_roles_get_permissions

> <AdminRolesGetPermissionsResponse> admin_roles_get_permissions(org_id, role_id)

Get role permissions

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 

begin
  # Get role permissions
  result = api_instance.admin_roles_get_permissions(org_id, role_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_get_permissions: #{e}"
end
```

#### Using the admin_roles_get_permissions_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminRolesGetPermissionsResponse>, Integer, Hash)> admin_roles_get_permissions_with_http_info(org_id, role_id)

```ruby
begin
  # Get role permissions
  data, status_code, headers = api_instance.admin_roles_get_permissions_with_http_info(org_id, role_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminRolesGetPermissionsResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_get_permissions_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |

### Return type

[**AdminRolesGetPermissionsResponse**](AdminRolesGetPermissionsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_roles_get_users

> <AdminRolesGetUsersResponse> admin_roles_get_users(org_id, role_id, opts)

Get users assigned to a role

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 
opts = {
  page: 56, # Integer | Page number.
  limit: 56 # Integer | Users per page (1 to 100).
}

begin
  # Get users assigned to a role
  result = api_instance.admin_roles_get_users(org_id, role_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_get_users: #{e}"
end
```

#### Using the admin_roles_get_users_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminRolesGetUsersResponse>, Integer, Hash)> admin_roles_get_users_with_http_info(org_id, role_id, opts)

```ruby
begin
  # Get users assigned to a role
  data, status_code, headers = api_instance.admin_roles_get_users_with_http_info(org_id, role_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminRolesGetUsersResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_get_users_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |
| **page** | **Integer** | Page number. | [optional][default to 1] |
| **limit** | **Integer** | Users per page (1 to 100). | [optional][default to 25] |

### Return type

[**AdminRolesGetUsersResponse**](AdminRolesGetUsersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_roles_list

> <AdminRolesListResponse> admin_roles_list(org_id, opts)

List all roles in the organization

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
opts = {
  page: 56, # Integer | Page number.
  limit: 56, # Integer | Roles per page (1 to 100).
  search: 'search_example', # String | Roles whose name or slug contains this text (case-sensitive).
  is_system: true, # Boolean | Only system roles (`true`) or only roles of the organization (`false`).
  sort_by: 'name', # String | Sort field.
  sort_dir: 'ASC' # String | Sort direction.
}

begin
  # List all roles in the organization
  result = api_instance.admin_roles_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_list: #{e}"
end
```

#### Using the admin_roles_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminRolesListResponse>, Integer, Hash)> admin_roles_list_with_http_info(org_id, opts)

```ruby
begin
  # List all roles in the organization
  data, status_code, headers = api_instance.admin_roles_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminRolesListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **page** | **Integer** | Page number. | [optional][default to 1] |
| **limit** | **Integer** | Roles per page (1 to 100). | [optional][default to 25] |
| **search** | **String** | Roles whose name or slug contains this text (case-sensitive). | [optional] |
| **is_system** | **Boolean** | Only system roles (&#x60;true&#x60;) or only roles of the organization (&#x60;false&#x60;). | [optional] |
| **sort_by** | **String** | Sort field. | [optional][default to &#39;name&#39;] |
| **sort_dir** | **String** | Sort direction. | [optional][default to &#39;ASC&#39;] |

### Return type

[**AdminRolesListResponse**](AdminRolesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_roles_remove_permission

> <MessageResponse> admin_roles_remove_permission(org_id, role_id, permission_id)

Remove a permission from a role

Needs `roles.assign-permissions` and `roles.edit`.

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 
permission_id = 'permission_id_example' # String | 

begin
  # Remove a permission from a role
  result = api_instance.admin_roles_remove_permission(org_id, role_id, permission_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_remove_permission: #{e}"
end
```

#### Using the admin_roles_remove_permission_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_roles_remove_permission_with_http_info(org_id, role_id, permission_id)

```ruby
begin
  # Remove a permission from a role
  data, status_code, headers = api_instance.admin_roles_remove_permission_with_http_info(org_id, role_id, permission_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_remove_permission_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |
| **permission_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_roles_remove_user

> <MessageResponse> admin_roles_remove_user(org_id, role_id, user_id)

Remove a user from a role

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 
user_id = 'user_id_example' # String | 

begin
  # Remove a user from a role
  result = api_instance.admin_roles_remove_user(org_id, role_id, user_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_remove_user: #{e}"
end
```

#### Using the admin_roles_remove_user_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_roles_remove_user_with_http_info(org_id, role_id, user_id)

```ruby
begin
  # Remove a user from a role
  data, status_code, headers = api_instance.admin_roles_remove_user_with_http_info(org_id, role_id, user_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_remove_user_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |
| **user_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_roles_update_permissions

> <AdminRolesCreateResponse> admin_roles_update_permissions(org_id, role_id, admin_roles_update_permissions_request)

Update role permissions (replaces all)

Needs `roles.assign-permissions` and `roles.edit`. `permissions` is the full list of permission slugs that the role should grant. The whole list is judged before anything changes: an unknown slug is 400 (`Unknown permission: <slug>`), and a built-in permission that the role does not hold yet must be one that the caller holds, otherwise 403. The organization's own permissions need nothing more. Either refusal changes nothing. Built-in permissions on the role that the caller does not hold are kept, whether or not the list names them. When the role starts to open the admin portal, each active holder that is not an administrator yet takes an admin seat; too few free seats refuse the whole change with 403 `plan_limit_reached`, and `requested` says how many seats it needs.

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 
admin_roles_update_permissions_request = LumoAuthApiClient::AdminRolesUpdatePermissionsRequest.new({permissions: ['permissions_example']}) # AdminRolesUpdatePermissionsRequest | 

begin
  # Update role permissions (replaces all)
  result = api_instance.admin_roles_update_permissions(org_id, role_id, admin_roles_update_permissions_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_update_permissions: #{e}"
end
```

#### Using the admin_roles_update_permissions_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminRolesCreateResponse>, Integer, Hash)> admin_roles_update_permissions_with_http_info(org_id, role_id, admin_roles_update_permissions_request)

```ruby
begin
  # Update role permissions (replaces all)
  data, status_code, headers = api_instance.admin_roles_update_permissions_with_http_info(org_id, role_id, admin_roles_update_permissions_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminRolesCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->admin_roles_update_permissions_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |
| **admin_roles_update_permissions_request** | [**AdminRolesUpdatePermissionsRequest**](AdminRolesUpdatePermissionsRequest.md) |  |  |

### Return type

[**AdminRolesCreateResponse**](AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## patch_admin_roles_update

> <AdminRolesCreateResponse> patch_admin_roles_update(org_id, role_id, put_admin_org_roles_update_request)

Update an existing role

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 
put_admin_org_roles_update_request = LumoAuthApiClient::PutAdminOrgRolesUpdateRequest.new # PutAdminOrgRolesUpdateRequest | 

begin
  # Update an existing role
  result = api_instance.patch_admin_roles_update(org_id, role_id, put_admin_org_roles_update_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->patch_admin_roles_update: #{e}"
end
```

#### Using the patch_admin_roles_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminRolesCreateResponse>, Integer, Hash)> patch_admin_roles_update_with_http_info(org_id, role_id, put_admin_org_roles_update_request)

```ruby
begin
  # Update an existing role
  data, status_code, headers = api_instance.patch_admin_roles_update_with_http_info(org_id, role_id, put_admin_org_roles_update_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminRolesCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->patch_admin_roles_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |
| **put_admin_org_roles_update_request** | [**PutAdminOrgRolesUpdateRequest**](PutAdminOrgRolesUpdateRequest.md) |  |  |

### Return type

[**AdminRolesCreateResponse**](AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## put_admin_roles_update

> <AdminRolesCreateResponse> put_admin_roles_update(org_id, role_id, put_admin_org_roles_update_request)

Update an existing role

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

api_instance = LumoAuthApiClient::AdminRolesApi.new
org_id = 'org_id_example' # String | 
role_id = 'role_id_example' # String | 
put_admin_org_roles_update_request = LumoAuthApiClient::PutAdminOrgRolesUpdateRequest.new # PutAdminOrgRolesUpdateRequest | 

begin
  # Update an existing role
  result = api_instance.put_admin_roles_update(org_id, role_id, put_admin_org_roles_update_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->put_admin_roles_update: #{e}"
end
```

#### Using the put_admin_roles_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminRolesCreateResponse>, Integer, Hash)> put_admin_roles_update_with_http_info(org_id, role_id, put_admin_org_roles_update_request)

```ruby
begin
  # Update an existing role
  data, status_code, headers = api_instance.put_admin_roles_update_with_http_info(org_id, role_id, put_admin_org_roles_update_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminRolesCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminRolesApi->put_admin_roles_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **role_id** | **String** |  |  |
| **put_admin_org_roles_update_request** | [**PutAdminOrgRolesUpdateRequest**](PutAdminOrgRolesUpdateRequest.md) |  |  |

### Return type

[**AdminRolesCreateResponse**](AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

