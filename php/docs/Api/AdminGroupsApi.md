# LumoAuth\ApiClient\AdminGroupsApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminGroupsAddMembers()**](AdminGroupsApi.md#adminGroupsAddMembers) | **POST** /orgs/{orgId}/api/v1/admin/groups/{groupId}/members | Add member(s) to group |
| [**adminGroupsAddRole()**](AdminGroupsApi.md#adminGroupsAddRole) | **POST** /orgs/{orgId}/api/v1/admin/groups/{groupId}/roles | Add a single role to a group |
| [**adminGroupsCreate()**](AdminGroupsApi.md#adminGroupsCreate) | **POST** /orgs/{orgId}/api/v1/admin/groups | Create a new group |
| [**adminGroupsDelete()**](AdminGroupsApi.md#adminGroupsDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/groups/{groupId} | Delete a group |
| [**adminGroupsGet()**](AdminGroupsApi.md#adminGroupsGet) | **GET** /orgs/{orgId}/api/v1/admin/groups/{groupId} | Get a single group by ID or slug |
| [**adminGroupsGetMembers()**](AdminGroupsApi.md#adminGroupsGetMembers) | **GET** /orgs/{orgId}/api/v1/admin/groups/{groupId}/members | Get group members |
| [**adminGroupsGroupsGetRoles()**](AdminGroupsApi.md#adminGroupsGroupsGetRoles) | **GET** /orgs/{orgId}/api/v1/admin/groups/{groupId}/roles | Get group roles |
| [**adminGroupsList()**](AdminGroupsApi.md#adminGroupsList) | **GET** /orgs/{orgId}/api/v1/admin/groups | List all groups in the organization |
| [**adminGroupsRemoveMember()**](AdminGroupsApi.md#adminGroupsRemoveMember) | **DELETE** /orgs/{orgId}/api/v1/admin/groups/{groupId}/members/{userId} | Remove member from group |
| [**adminGroupsRemoveRole()**](AdminGroupsApi.md#adminGroupsRemoveRole) | **DELETE** /orgs/{orgId}/api/v1/admin/groups/{groupId}/roles/{roleId} | Remove a role from a group |
| [**adminGroupsUpdateRoles()**](AdminGroupsApi.md#adminGroupsUpdateRoles) | **PUT** /orgs/{orgId}/api/v1/admin/groups/{groupId}/roles | Update group roles (replaces all existing roles) |
| [**patchAdminGroupsUpdate()**](AdminGroupsApi.md#patchAdminGroupsUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/groups/{groupId} | Update an existing group |
| [**putAdminGroupsUpdate()**](AdminGroupsApi.md#putAdminGroupsUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/groups/{groupId} | Update an existing group |


## `adminGroupsAddMembers()`

```php
adminGroupsAddMembers($orgId, $groupId, $adminGroupsAddMembersRequest): \LumoAuth\ApiClient\Model\AdminGroupsCreateResponse
```

Add member(s) to group

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string
$adminGroupsAddMembersRequest = new \LumoAuth\ApiClient\Model\AdminGroupsAddMembersRequest(); // \LumoAuth\ApiClient\Model\AdminGroupsAddMembersRequest

try {
    $result = $apiInstance->adminGroupsAddMembers($orgId, $groupId, $adminGroupsAddMembersRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsAddMembers: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |
| **adminGroupsAddMembersRequest** | [**\LumoAuth\ApiClient\Model\AdminGroupsAddMembersRequest**](../Model/AdminGroupsAddMembersRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsCreateResponse**](../Model/AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsAddRole()`

```php
adminGroupsAddRole($orgId, $groupId, $adminGroupsAddRoleRequest): \LumoAuth\ApiClient\Model\MessageResponse
```

Add a single role to a group

A role can be given to a group only when it belongs to this organization and the caller may grant every permission in it (every built-in one the caller holds; the organization's own ones need `roles.assign-permissions`, and an API key or access token also needs `admin:roles:write` or `admin:permissions:write`); otherwise the answer is 403 and nothing is stored. The built-in administrator role follows the same rule. When a role opens the admin portal (the built-in one or any role with a portal permission), each active member of the group who is not an administrator yet takes an admin seat (403 `plan_limit_reached` when the plan has too few left).

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string
$adminGroupsAddRoleRequest = new \LumoAuth\ApiClient\Model\AdminGroupsAddRoleRequest(); // \LumoAuth\ApiClient\Model\AdminGroupsAddRoleRequest

try {
    $result = $apiInstance->adminGroupsAddRole($orgId, $groupId, $adminGroupsAddRoleRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsAddRole: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |
| **adminGroupsAddRoleRequest** | [**\LumoAuth\ApiClient\Model\AdminGroupsAddRoleRequest**](../Model/AdminGroupsAddRoleRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\MessageResponse**](../Model/MessageResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsCreate()`

```php
adminGroupsCreate($orgId, $adminGroupsCreateRequest): \LumoAuth\ApiClient\Model\AdminGroupsCreateResponse
```

Create a new group

Optional `roles` is a list of role slugs. An unknown slug is 400. A role can be given to a group only when it belongs to this organization and the caller may grant every permission in it (every built-in one the caller holds; the organization's own ones need `roles.assign-permissions`, and an API key or access token also needs `admin:roles:write` or `admin:permissions:write`); otherwise the answer is 403 and nothing is stored. The built-in administrator role follows the same rule. When a role opens the admin portal (the built-in one or any role with a portal permission), each active member of the group who is not an administrator yet takes an admin seat (403 `plan_limit_reached` when the plan has too few left).

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminGroupsCreateRequest = new \LumoAuth\ApiClient\Model\AdminGroupsCreateRequest(); // \LumoAuth\ApiClient\Model\AdminGroupsCreateRequest

try {
    $result = $apiInstance->adminGroupsCreate($orgId, $adminGroupsCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminGroupsCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminGroupsCreateRequest**](../Model/AdminGroupsCreateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsCreateResponse**](../Model/AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsDelete()`

```php
adminGroupsDelete($orgId, $groupId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete a group

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string

try {
    $result = $apiInstance->adminGroupsDelete($orgId, $groupId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\MessageResponse**](../Model/MessageResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsGet()`

```php
adminGroupsGet($orgId, $groupId): \LumoAuth\ApiClient\Model\AdminGroupsGetResponse
```

Get a single group by ID or slug

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string

try {
    $result = $apiInstance->adminGroupsGet($orgId, $groupId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsGetResponse**](../Model/AdminGroupsGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsGetMembers()`

```php
adminGroupsGetMembers($orgId, $groupId, $page, $limit): \LumoAuth\ApiClient\Model\AdminGroupsGetMembersResponse
```

Get group members

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string
$page = 1; // int | Page number.
$limit = 25; // int | Members per page (1 to 100).

try {
    $result = $apiInstance->adminGroupsGetMembers($orgId, $groupId, $page, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsGetMembers: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |
| **page** | **int**| Page number. | [optional] [default to 1] |
| **limit** | **int**| Members per page (1 to 100). | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsGetMembersResponse**](../Model/AdminGroupsGetMembersResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsGroupsGetRoles()`

```php
adminGroupsGroupsGetRoles($orgId, $groupId): \LumoAuth\ApiClient\Model\AdminGroupsGroupsGetRolesResponse
```

Get group roles

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string

try {
    $result = $apiInstance->adminGroupsGroupsGetRoles($orgId, $groupId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsGroupsGetRoles: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsGroupsGetRolesResponse**](../Model/AdminGroupsGroupsGetRolesResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsList()`

```php
adminGroupsList($orgId, $page, $limit, $search, $sortBy, $sortDir): \LumoAuth\ApiClient\Model\AdminGroupsListResponse
```

List all groups in the organization

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$page = 1; // int | Page number.
$limit = 25; // int | Groups per page (1 to 100).
$search = 'search_example'; // string | Groups whose name or slug contains this text (case-sensitive).
$sortBy = 'name'; // string | Sort field.
$sortDir = 'ASC'; // string | Sort direction.

try {
    $result = $apiInstance->adminGroupsList($orgId, $page, $limit, $search, $sortBy, $sortDir);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **page** | **int**| Page number. | [optional] [default to 1] |
| **limit** | **int**| Groups per page (1 to 100). | [optional] [default to 25] |
| **search** | **string**| Groups whose name or slug contains this text (case-sensitive). | [optional] |
| **sortBy** | **string**| Sort field. | [optional] [default to &#39;name&#39;] |
| **sortDir** | **string**| Sort direction. | [optional] [default to &#39;ASC&#39;] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsListResponse**](../Model/AdminGroupsListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsRemoveMember()`

```php
adminGroupsRemoveMember($orgId, $groupId, $userId): \LumoAuth\ApiClient\Model\MessageResponse
```

Remove member from group

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string
$userId = 'userId_example'; // string

try {
    $result = $apiInstance->adminGroupsRemoveMember($orgId, $groupId, $userId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsRemoveMember: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |
| **userId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\MessageResponse**](../Model/MessageResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsRemoveRole()`

```php
adminGroupsRemoveRole($orgId, $groupId, $roleId): \LumoAuth\ApiClient\Model\MessageResponse
```

Remove a role from a group

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string
$roleId = 'roleId_example'; // string

try {
    $result = $apiInstance->adminGroupsRemoveRole($orgId, $groupId, $roleId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsRemoveRole: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |
| **roleId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\MessageResponse**](../Model/MessageResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminGroupsUpdateRoles()`

```php
adminGroupsUpdateRoles($orgId, $groupId, $adminGroupsUpdateRolesRequest): \LumoAuth\ApiClient\Model\AdminGroupsCreateResponse
```

Update group roles (replaces all existing roles)

`roles` is the full list of role slugs. An unknown slug is 400. A role can be given to a group only when it belongs to this organization and the caller may grant every permission in it (every built-in one the caller holds; the organization's own ones need `roles.assign-permissions`, and an API key or access token also needs `admin:roles:write` or `admin:permissions:write`); otherwise the answer is 403 and nothing is stored. The built-in administrator role follows the same rule. When a role opens the admin portal (the built-in one or any role with a portal permission), each active member of the group who is not an administrator yet takes an admin seat (403 `plan_limit_reached` when the plan has too few left). Roles already on the group that the caller could not grant stay on it whatever the list says.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string
$adminGroupsUpdateRolesRequest = new \LumoAuth\ApiClient\Model\AdminGroupsUpdateRolesRequest(); // \LumoAuth\ApiClient\Model\AdminGroupsUpdateRolesRequest

try {
    $result = $apiInstance->adminGroupsUpdateRoles($orgId, $groupId, $adminGroupsUpdateRolesRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->adminGroupsUpdateRoles: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |
| **adminGroupsUpdateRolesRequest** | [**\LumoAuth\ApiClient\Model\AdminGroupsUpdateRolesRequest**](../Model/AdminGroupsUpdateRolesRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsCreateResponse**](../Model/AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `patchAdminGroupsUpdate()`

```php
patchAdminGroupsUpdate($orgId, $groupId, $putAdminGroupsUpdateRequest): \LumoAuth\ApiClient\Model\AdminGroupsCreateResponse
```

Update an existing group

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string
$putAdminGroupsUpdateRequest = new \LumoAuth\ApiClient\Model\PutAdminGroupsUpdateRequest(); // \LumoAuth\ApiClient\Model\PutAdminGroupsUpdateRequest

try {
    $result = $apiInstance->patchAdminGroupsUpdate($orgId, $groupId, $putAdminGroupsUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->patchAdminGroupsUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |
| **putAdminGroupsUpdateRequest** | [**\LumoAuth\ApiClient\Model\PutAdminGroupsUpdateRequest**](../Model/PutAdminGroupsUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsCreateResponse**](../Model/AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `putAdminGroupsUpdate()`

```php
putAdminGroupsUpdate($orgId, $groupId, $putAdminGroupsUpdateRequest): \LumoAuth\ApiClient\Model\AdminGroupsCreateResponse
```

Update an existing group

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure API key authorization: ApiKeyAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKey('X-API-Key', 'YOUR_API_KEY');
// Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
// $config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setApiKeyPrefix('X-API-Key', 'Bearer');

// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AdminGroupsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$groupId = 'groupId_example'; // string
$putAdminGroupsUpdateRequest = new \LumoAuth\ApiClient\Model\PutAdminGroupsUpdateRequest(); // \LumoAuth\ApiClient\Model\PutAdminGroupsUpdateRequest

try {
    $result = $apiInstance->putAdminGroupsUpdate($orgId, $groupId, $putAdminGroupsUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGroupsApi->putAdminGroupsUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **groupId** | **string**|  | |
| **putAdminGroupsUpdateRequest** | [**\LumoAuth\ApiClient\Model\PutAdminGroupsUpdateRequest**](../Model/PutAdminGroupsUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminGroupsCreateResponse**](../Model/AdminGroupsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
