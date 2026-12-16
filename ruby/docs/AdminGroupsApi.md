# LumoAuthApiClient::AdminGroupsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
| ------ | ------------ | ----------- |
| [**admin_groups_add_members**](AdminGroupsApi.md#admin_groups_add_members) | **POST** /orgs/{orgId}/api/v1/admin/groups/{groupId}/members | Add member(s) to group |
| [**admin_groups_add_role**](AdminGroupsApi.md#admin_groups_add_role) | **POST** /orgs/{orgId}/api/v1/admin/groups/{groupId}/roles | Add a single role to a group |
| [**admin_groups_create**](AdminGroupsApi.md#admin_groups_create) | **POST** /orgs/{orgId}/api/v1/admin/groups | Create a new group |
| [**admin_groups_delete**](AdminGroupsApi.md#admin_groups_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/groups/{groupId} | Delete a group |
| [**admin_groups_get**](AdminGroupsApi.md#admin_groups_get) | **GET** /orgs/{orgId}/api/v1/admin/groups/{groupId} | Get a single group by ID or slug |
| [**admin_groups_get_members**](AdminGroupsApi.md#admin_groups_get_members) | **GET** /orgs/{orgId}/api/v1/admin/groups/{groupId}/members | Get group members |
| [**admin_groups_groups_get_roles**](AdminGroupsApi.md#admin_groups_groups_get_roles) | **GET** /orgs/{orgId}/api/v1/admin/groups/{groupId}/roles | Get group roles |
| [**admin_groups_list**](AdminGroupsApi.md#admin_groups_list) | **GET** /orgs/{orgId}/api/v1/admin/groups | List all groups in the organization |
| [**admin_groups_remove_member**](AdminGroupsApi.md#admin_groups_remove_member) | **DELETE** /orgs/{orgId}/api/v1/admin/groups/{groupId}/members/{userId} | Remove member from group |
| [**admin_groups_remove_role**](AdminGroupsApi.md#admin_groups_remove_role) | **DELETE** /orgs/{orgId}/api/v1/admin/groups/{groupId}/roles/{roleId} | Remove a role from a group |
| [**admin_groups_update_roles**](AdminGroupsApi.md#admin_groups_update_roles) | **PUT** /orgs/{orgId}/api/v1/admin/groups/{groupId}/roles | Update group roles (replaces all existing roles) |
| [**patch_admin_groups_update**](AdminGroupsApi.md#patch_admin_groups_update) | **PATCH** /orgs/{orgId}/api/v1/admin/groups/{groupId} | Update an existing group |
| [**put_admin_groups_update**](AdminGroupsApi.md#put_admin_groups_update) | **PUT** /orgs/{orgId}/api/v1/admin/groups/{groupId} | Update an existing group |


## admin_groups_add_members

> <AdminGroupsCreateResponse> admin_groups_add_members(org_id, group_id, admin_groups_add_members_request)

Add member(s) to group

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 
admin_groups_add_members_request = LumoAuthApiClient::AdminGroupsAddMembersRequest.new # AdminGroupsAddMembersRequest | 

begin
  # Add member(s) to group
  result = api_instance.admin_groups_add_members(org_id, group_id, admin_groups_add_members_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_add_members: #{e}"
end
```

#### Using the admin_groups_add_members_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsCreateResponse>, Integer, Hash)> admin_groups_add_members_with_http_info(org_id, group_id, admin_groups_add_members_request)

```ruby
begin
  # Add member(s) to group
  data, status_code, headers = api_instance.admin_groups_add_members_with_http_info(org_id, group_id, admin_groups_add_members_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_add_members_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |
| **admin_groups_add_members_request** | [**AdminGroupsAddMembersRequest**](AdminGroupsAddMembersRequest.md) |  |  |

### Return type

[**AdminGroupsCreateResponse**](AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_groups_add_role

> <MessageResponse> admin_groups_add_role(org_id, group_id, admin_groups_add_role_request)

Add a single role to a group

A role can be given to a group only when it belongs to this organization and the caller may grant every permission in it (every built-in one the caller holds; the organization's own ones need `roles.assign-permissions`, and an API key or access token also needs `admin:roles:write` or `admin:permissions:write`); otherwise the answer is 403 and nothing is stored. The built-in administrator role follows the same rule. When a role opens the admin portal (the built-in one or any role with a portal permission), each active member of the group who is not an administrator yet takes an admin seat (403 `plan_limit_reached` when the plan has too few left).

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 
admin_groups_add_role_request = LumoAuthApiClient::AdminGroupsAddRoleRequest.new({role_id: 37}) # AdminGroupsAddRoleRequest | 

begin
  # Add a single role to a group
  result = api_instance.admin_groups_add_role(org_id, group_id, admin_groups_add_role_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_add_role: #{e}"
end
```

#### Using the admin_groups_add_role_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_groups_add_role_with_http_info(org_id, group_id, admin_groups_add_role_request)

```ruby
begin
  # Add a single role to a group
  data, status_code, headers = api_instance.admin_groups_add_role_with_http_info(org_id, group_id, admin_groups_add_role_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_add_role_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |
| **admin_groups_add_role_request** | [**AdminGroupsAddRoleRequest**](AdminGroupsAddRoleRequest.md) |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_groups_create

> <AdminGroupsCreateResponse> admin_groups_create(org_id, admin_groups_create_request)

Create a new group

Optional `roles` is a list of role slugs. An unknown slug is 400. A role can be given to a group only when it belongs to this organization and the caller may grant every permission in it (every built-in one the caller holds; the organization's own ones need `roles.assign-permissions`, and an API key or access token also needs `admin:roles:write` or `admin:permissions:write`); otherwise the answer is 403 and nothing is stored. The built-in administrator role follows the same rule. When a role opens the admin portal (the built-in one or any role with a portal permission), each active member of the group who is not an administrator yet takes an admin seat (403 `plan_limit_reached` when the plan has too few left).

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
admin_groups_create_request = LumoAuthApiClient::AdminGroupsCreateRequest.new({name: 'name_example'}) # AdminGroupsCreateRequest | 

begin
  # Create a new group
  result = api_instance.admin_groups_create(org_id, admin_groups_create_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_create: #{e}"
end
```

#### Using the admin_groups_create_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsCreateResponse>, Integer, Hash)> admin_groups_create_with_http_info(org_id, admin_groups_create_request)

```ruby
begin
  # Create a new group
  data, status_code, headers = api_instance.admin_groups_create_with_http_info(org_id, admin_groups_create_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_create_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **admin_groups_create_request** | [**AdminGroupsCreateRequest**](AdminGroupsCreateRequest.md) |  |  |

### Return type

[**AdminGroupsCreateResponse**](AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## admin_groups_delete

> <MessageResponse> admin_groups_delete(org_id, group_id)

Delete a group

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 

begin
  # Delete a group
  result = api_instance.admin_groups_delete(org_id, group_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_delete: #{e}"
end
```

#### Using the admin_groups_delete_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_groups_delete_with_http_info(org_id, group_id)

```ruby
begin
  # Delete a group
  data, status_code, headers = api_instance.admin_groups_delete_with_http_info(org_id, group_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_delete_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_groups_get

> <AdminGroupsGetResponse> admin_groups_get(org_id, group_id)

Get a single group by ID or slug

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 

begin
  # Get a single group by ID or slug
  result = api_instance.admin_groups_get(org_id, group_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_get: #{e}"
end
```

#### Using the admin_groups_get_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsGetResponse>, Integer, Hash)> admin_groups_get_with_http_info(org_id, group_id)

```ruby
begin
  # Get a single group by ID or slug
  data, status_code, headers = api_instance.admin_groups_get_with_http_info(org_id, group_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsGetResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_get_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |

### Return type

[**AdminGroupsGetResponse**](AdminGroupsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_groups_get_members

> <AdminGroupsGetMembersResponse> admin_groups_get_members(org_id, group_id, opts)

Get group members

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 
opts = {
  page: 56, # Integer | Page number.
  limit: 56 # Integer | Members per page (1 to 100).
}

begin
  # Get group members
  result = api_instance.admin_groups_get_members(org_id, group_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_get_members: #{e}"
end
```

#### Using the admin_groups_get_members_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsGetMembersResponse>, Integer, Hash)> admin_groups_get_members_with_http_info(org_id, group_id, opts)

```ruby
begin
  # Get group members
  data, status_code, headers = api_instance.admin_groups_get_members_with_http_info(org_id, group_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsGetMembersResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_get_members_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |
| **page** | **Integer** | Page number. | [optional][default to 1] |
| **limit** | **Integer** | Members per page (1 to 100). | [optional][default to 25] |

### Return type

[**AdminGroupsGetMembersResponse**](AdminGroupsGetMembersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_groups_groups_get_roles

> <AdminGroupsGroupsGetRolesResponse> admin_groups_groups_get_roles(org_id, group_id)

Get group roles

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 

begin
  # Get group roles
  result = api_instance.admin_groups_groups_get_roles(org_id, group_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_groups_get_roles: #{e}"
end
```

#### Using the admin_groups_groups_get_roles_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsGroupsGetRolesResponse>, Integer, Hash)> admin_groups_groups_get_roles_with_http_info(org_id, group_id)

```ruby
begin
  # Get group roles
  data, status_code, headers = api_instance.admin_groups_groups_get_roles_with_http_info(org_id, group_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsGroupsGetRolesResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_groups_get_roles_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |

### Return type

[**AdminGroupsGroupsGetRolesResponse**](AdminGroupsGroupsGetRolesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_groups_list

> <AdminGroupsListResponse> admin_groups_list(org_id, opts)

List all groups in the organization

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
opts = {
  page: 56, # Integer | Page number.
  limit: 56, # Integer | Groups per page (1 to 100).
  search: 'search_example', # String | Groups whose name or slug contains this text (case-sensitive).
  sort_by: 'name', # String | Sort field.
  sort_dir: 'ASC' # String | Sort direction.
}

begin
  # List all groups in the organization
  result = api_instance.admin_groups_list(org_id, opts)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_list: #{e}"
end
```

#### Using the admin_groups_list_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsListResponse>, Integer, Hash)> admin_groups_list_with_http_info(org_id, opts)

```ruby
begin
  # List all groups in the organization
  data, status_code, headers = api_instance.admin_groups_list_with_http_info(org_id, opts)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsListResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_list_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **page** | **Integer** | Page number. | [optional][default to 1] |
| **limit** | **Integer** | Groups per page (1 to 100). | [optional][default to 25] |
| **search** | **String** | Groups whose name or slug contains this text (case-sensitive). | [optional] |
| **sort_by** | **String** | Sort field. | [optional][default to &#39;name&#39;] |
| **sort_dir** | **String** | Sort direction. | [optional][default to &#39;ASC&#39;] |

### Return type

[**AdminGroupsListResponse**](AdminGroupsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_groups_remove_member

> <MessageResponse> admin_groups_remove_member(org_id, group_id, user_id)

Remove member from group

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 
user_id = 'user_id_example' # String | 

begin
  # Remove member from group
  result = api_instance.admin_groups_remove_member(org_id, group_id, user_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_remove_member: #{e}"
end
```

#### Using the admin_groups_remove_member_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_groups_remove_member_with_http_info(org_id, group_id, user_id)

```ruby
begin
  # Remove member from group
  data, status_code, headers = api_instance.admin_groups_remove_member_with_http_info(org_id, group_id, user_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_remove_member_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |
| **user_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_groups_remove_role

> <MessageResponse> admin_groups_remove_role(org_id, group_id, role_id)

Remove a role from a group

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 
role_id = 'role_id_example' # String | 

begin
  # Remove a role from a group
  result = api_instance.admin_groups_remove_role(org_id, group_id, role_id)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_remove_role: #{e}"
end
```

#### Using the admin_groups_remove_role_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<MessageResponse>, Integer, Hash)> admin_groups_remove_role_with_http_info(org_id, group_id, role_id)

```ruby
begin
  # Remove a role from a group
  data, status_code, headers = api_instance.admin_groups_remove_role_with_http_info(org_id, group_id, role_id)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <MessageResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_remove_role_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |
| **role_id** | **String** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json


## admin_groups_update_roles

> <AdminGroupsCreateResponse> admin_groups_update_roles(org_id, group_id, admin_groups_update_roles_request)

Update group roles (replaces all existing roles)

`roles` is the full list of role slugs. An unknown slug is 400. A role can be given to a group only when it belongs to this organization and the caller may grant every permission in it (every built-in one the caller holds; the organization's own ones need `roles.assign-permissions`, and an API key or access token also needs `admin:roles:write` or `admin:permissions:write`); otherwise the answer is 403 and nothing is stored. The built-in administrator role follows the same rule. When a role opens the admin portal (the built-in one or any role with a portal permission), each active member of the group who is not an administrator yet takes an admin seat (403 `plan_limit_reached` when the plan has too few left). Roles already on the group that the caller could not grant stay on it whatever the list says.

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 
admin_groups_update_roles_request = LumoAuthApiClient::AdminGroupsUpdateRolesRequest.new({roles: ['roles_example']}) # AdminGroupsUpdateRolesRequest | 

begin
  # Update group roles (replaces all existing roles)
  result = api_instance.admin_groups_update_roles(org_id, group_id, admin_groups_update_roles_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_update_roles: #{e}"
end
```

#### Using the admin_groups_update_roles_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsCreateResponse>, Integer, Hash)> admin_groups_update_roles_with_http_info(org_id, group_id, admin_groups_update_roles_request)

```ruby
begin
  # Update group roles (replaces all existing roles)
  data, status_code, headers = api_instance.admin_groups_update_roles_with_http_info(org_id, group_id, admin_groups_update_roles_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->admin_groups_update_roles_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |
| **admin_groups_update_roles_request** | [**AdminGroupsUpdateRolesRequest**](AdminGroupsUpdateRolesRequest.md) |  |  |

### Return type

[**AdminGroupsCreateResponse**](AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## patch_admin_groups_update

> <AdminGroupsCreateResponse> patch_admin_groups_update(org_id, group_id, put_admin_groups_update_request)

Update an existing group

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 
put_admin_groups_update_request = LumoAuthApiClient::PutAdminGroupsUpdateRequest.new # PutAdminGroupsUpdateRequest | 

begin
  # Update an existing group
  result = api_instance.patch_admin_groups_update(org_id, group_id, put_admin_groups_update_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->patch_admin_groups_update: #{e}"
end
```

#### Using the patch_admin_groups_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsCreateResponse>, Integer, Hash)> patch_admin_groups_update_with_http_info(org_id, group_id, put_admin_groups_update_request)

```ruby
begin
  # Update an existing group
  data, status_code, headers = api_instance.patch_admin_groups_update_with_http_info(org_id, group_id, put_admin_groups_update_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->patch_admin_groups_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |
| **put_admin_groups_update_request** | [**PutAdminGroupsUpdateRequest**](PutAdminGroupsUpdateRequest.md) |  |  |

### Return type

[**AdminGroupsCreateResponse**](AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json


## put_admin_groups_update

> <AdminGroupsCreateResponse> put_admin_groups_update(org_id, group_id, put_admin_groups_update_request)

Update an existing group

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

api_instance = LumoAuthApiClient::AdminGroupsApi.new
org_id = 'org_id_example' # String | 
group_id = 'group_id_example' # String | 
put_admin_groups_update_request = LumoAuthApiClient::PutAdminGroupsUpdateRequest.new # PutAdminGroupsUpdateRequest | 

begin
  # Update an existing group
  result = api_instance.put_admin_groups_update(org_id, group_id, put_admin_groups_update_request)
  p result
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->put_admin_groups_update: #{e}"
end
```

#### Using the put_admin_groups_update_with_http_info variant

This returns an Array which contains the response data, status code and headers.

> <Array(<AdminGroupsCreateResponse>, Integer, Hash)> put_admin_groups_update_with_http_info(org_id, group_id, put_admin_groups_update_request)

```ruby
begin
  # Update an existing group
  data, status_code, headers = api_instance.put_admin_groups_update_with_http_info(org_id, group_id, put_admin_groups_update_request)
  p status_code # => 2xx
  p headers # => { ... }
  p data # => <AdminGroupsCreateResponse>
rescue LumoAuthApiClient::ApiError => e
  puts "Error when calling AdminGroupsApi->put_admin_groups_update_with_http_info: #{e}"
end
```

### Parameters

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **org_id** | **String** |  |  |
| **group_id** | **String** |  |  |
| **put_admin_groups_update_request** | [**PutAdminGroupsUpdateRequest**](PutAdminGroupsUpdateRequest.md) |  |  |

### Return type

[**AdminGroupsCreateResponse**](AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

