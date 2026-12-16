# LumoAuth\ApiClient\AdminRolesApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminRolesAddPermissions()**](AdminRolesApi.md#adminRolesAddPermissions) | **POST** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Add permission(s) to a role |
| [**adminRolesAddUser()**](AdminRolesApi.md#adminRolesAddUser) | **POST** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users | Assign a user to a role |
| [**adminRolesCreate()**](AdminRolesApi.md#adminRolesCreate) | **POST** /orgs/{orgId}/api/v1/admin/roles | Create a new role |
| [**adminRolesDelete()**](AdminRolesApi.md#adminRolesDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Delete a role |
| [**adminRolesGet()**](AdminRolesApi.md#adminRolesGet) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Get a single role by ID or slug |
| [**adminRolesGetPermissions()**](AdminRolesApi.md#adminRolesGetPermissions) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Get role permissions |
| [**adminRolesGetUsers()**](AdminRolesApi.md#adminRolesGetUsers) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users | Get users assigned to a role |
| [**adminRolesList()**](AdminRolesApi.md#adminRolesList) | **GET** /orgs/{orgId}/api/v1/admin/roles | List all roles in the organization |
| [**adminRolesRemovePermission()**](AdminRolesApi.md#adminRolesRemovePermission) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions/{permissionId} | Remove a permission from a role |
| [**adminRolesRemoveUser()**](AdminRolesApi.md#adminRolesRemoveUser) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users/{userId} | Remove a user from a role |
| [**adminRolesUpdatePermissions()**](AdminRolesApi.md#adminRolesUpdatePermissions) | **PUT** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Update role permissions (replaces all) |
| [**patchAdminRolesUpdate()**](AdminRolesApi.md#patchAdminRolesUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Update an existing role |
| [**putAdminRolesUpdate()**](AdminRolesApi.md#putAdminRolesUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Update an existing role |


## `adminRolesAddPermissions()`

```php
adminRolesAddPermissions($orgId, $roleId, $adminRolesAddPermissionsRequest): \LumoAuth\ApiClient\Model\MessageResponse
```

Add permission(s) to a role

Needs `roles.assign-permissions` and `roles.edit`. Takes `permissionId` or a list `permissionIds`. Every id is judged before anything changes: an unknown id is 400 (`Unknown permission: <id>`), and a built-in permission that the caller does not hold is 403 (the organization's own permissions need nothing more). Either refusal adds nothing. A permission that the role already holds is left as it is. When the role starts to open the admin portal, each active holder that is not an administrator yet takes an admin seat; too few free seats refuse the whole request with 403 `plan_limit_reached`, and `requested` says how many seats it needs.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string
$adminRolesAddPermissionsRequest = new \LumoAuth\ApiClient\Model\AdminRolesAddPermissionsRequest(); // \LumoAuth\ApiClient\Model\AdminRolesAddPermissionsRequest

try {
    $result = $apiInstance->adminRolesAddPermissions($orgId, $roleId, $adminRolesAddPermissionsRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesAddPermissions: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |
| **adminRolesAddPermissionsRequest** | [**\LumoAuth\ApiClient\Model\AdminRolesAddPermissionsRequest**](../Model/AdminRolesAddPermissionsRequest.md)|  | |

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

## `adminRolesAddUser()`

```php
adminRolesAddUser($orgId, $roleId, $adminRolesAddUserRequest): \LumoAuth\ApiClient\Model\MessageResponse
```

Assign a user to a role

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string
$adminRolesAddUserRequest = new \LumoAuth\ApiClient\Model\AdminRolesAddUserRequest(); // \LumoAuth\ApiClient\Model\AdminRolesAddUserRequest

try {
    $result = $apiInstance->adminRolesAddUser($orgId, $roleId, $adminRolesAddUserRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesAddUser: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |
| **adminRolesAddUserRequest** | [**\LumoAuth\ApiClient\Model\AdminRolesAddUserRequest**](../Model/AdminRolesAddUserRequest.md)|  | |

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

## `adminRolesCreate()`

```php
adminRolesCreate($orgId, $adminRolesCreateRequest): \LumoAuth\ApiClient\Model\AdminRolesCreateResponse
```

Create a new role

Optional `permissions` is a list of permission slugs. Giving it needs `roles.assign-permissions` as well as `roles.create`, and every built-in permission must be one that the caller holds (the organization's own permissions need nothing more); otherwise the answer is 403 and no role is created. An unknown slug is 400.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminRolesCreateRequest = new \LumoAuth\ApiClient\Model\AdminRolesCreateRequest(); // \LumoAuth\ApiClient\Model\AdminRolesCreateRequest

try {
    $result = $apiInstance->adminRolesCreate($orgId, $adminRolesCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminRolesCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminRolesCreateRequest**](../Model/AdminRolesCreateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminRolesCreateResponse**](../Model/AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminRolesDelete()`

```php
adminRolesDelete($orgId, $roleId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete a role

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string

try {
    $result = $apiInstance->adminRolesDelete($orgId, $roleId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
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

## `adminRolesGet()`

```php
adminRolesGet($orgId, $roleId): \LumoAuth\ApiClient\Model\AdminRolesGetResponse
```

Get a single role by ID or slug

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string

try {
    $result = $apiInstance->adminRolesGet($orgId, $roleId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminRolesGetResponse**](../Model/AdminRolesGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminRolesGetPermissions()`

```php
adminRolesGetPermissions($orgId, $roleId): \LumoAuth\ApiClient\Model\AdminRolesGetPermissionsResponse
```

Get role permissions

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string

try {
    $result = $apiInstance->adminRolesGetPermissions($orgId, $roleId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesGetPermissions: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminRolesGetPermissionsResponse**](../Model/AdminRolesGetPermissionsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminRolesGetUsers()`

```php
adminRolesGetUsers($orgId, $roleId, $page, $limit): \LumoAuth\ApiClient\Model\AdminRolesGetUsersResponse
```

Get users assigned to a role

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string
$page = 1; // int | Page number.
$limit = 25; // int | Users per page (1 to 100).

try {
    $result = $apiInstance->adminRolesGetUsers($orgId, $roleId, $page, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesGetUsers: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |
| **page** | **int**| Page number. | [optional] [default to 1] |
| **limit** | **int**| Users per page (1 to 100). | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminRolesGetUsersResponse**](../Model/AdminRolesGetUsersResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminRolesList()`

```php
adminRolesList($orgId, $page, $limit, $search, $isSystem, $sortBy, $sortDir): \LumoAuth\ApiClient\Model\AdminRolesListResponse
```

List all roles in the organization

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$page = 1; // int | Page number.
$limit = 25; // int | Roles per page (1 to 100).
$search = 'search_example'; // string | Roles whose name or slug contains this text (case-sensitive).
$isSystem = True; // bool | Only system roles (`true`) or only roles of the organization (`false`).
$sortBy = 'name'; // string | Sort field.
$sortDir = 'ASC'; // string | Sort direction.

try {
    $result = $apiInstance->adminRolesList($orgId, $page, $limit, $search, $isSystem, $sortBy, $sortDir);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **page** | **int**| Page number. | [optional] [default to 1] |
| **limit** | **int**| Roles per page (1 to 100). | [optional] [default to 25] |
| **search** | **string**| Roles whose name or slug contains this text (case-sensitive). | [optional] |
| **isSystem** | **bool**| Only system roles (&#x60;true&#x60;) or only roles of the organization (&#x60;false&#x60;). | [optional] |
| **sortBy** | **string**| Sort field. | [optional] [default to &#39;name&#39;] |
| **sortDir** | **string**| Sort direction. | [optional] [default to &#39;ASC&#39;] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminRolesListResponse**](../Model/AdminRolesListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminRolesRemovePermission()`

```php
adminRolesRemovePermission($orgId, $roleId, $permissionId): \LumoAuth\ApiClient\Model\MessageResponse
```

Remove a permission from a role

Needs `roles.assign-permissions` and `roles.edit`.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string
$permissionId = 'permissionId_example'; // string

try {
    $result = $apiInstance->adminRolesRemovePermission($orgId, $roleId, $permissionId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesRemovePermission: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |
| **permissionId** | **string**|  | |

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

## `adminRolesRemoveUser()`

```php
adminRolesRemoveUser($orgId, $roleId, $userId): \LumoAuth\ApiClient\Model\MessageResponse
```

Remove a user from a role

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string
$userId = 'userId_example'; // string

try {
    $result = $apiInstance->adminRolesRemoveUser($orgId, $roleId, $userId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesRemoveUser: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |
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

## `adminRolesUpdatePermissions()`

```php
adminRolesUpdatePermissions($orgId, $roleId, $adminRolesUpdatePermissionsRequest): \LumoAuth\ApiClient\Model\AdminRolesCreateResponse
```

Update role permissions (replaces all)

Needs `roles.assign-permissions` and `roles.edit`. `permissions` is the full list of permission slugs that the role should grant. The whole list is judged before anything changes: an unknown slug is 400 (`Unknown permission: <slug>`), and a built-in permission that the role does not hold yet must be one that the caller holds, otherwise 403. The organization's own permissions need nothing more. Either refusal changes nothing. Built-in permissions on the role that the caller does not hold are kept, whether or not the list names them. When the role starts to open the admin portal, each active holder that is not an administrator yet takes an admin seat; too few free seats refuse the whole change with 403 `plan_limit_reached`, and `requested` says how many seats it needs.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string
$adminRolesUpdatePermissionsRequest = new \LumoAuth\ApiClient\Model\AdminRolesUpdatePermissionsRequest(); // \LumoAuth\ApiClient\Model\AdminRolesUpdatePermissionsRequest

try {
    $result = $apiInstance->adminRolesUpdatePermissions($orgId, $roleId, $adminRolesUpdatePermissionsRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->adminRolesUpdatePermissions: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |
| **adminRolesUpdatePermissionsRequest** | [**\LumoAuth\ApiClient\Model\AdminRolesUpdatePermissionsRequest**](../Model/AdminRolesUpdatePermissionsRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminRolesCreateResponse**](../Model/AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `patchAdminRolesUpdate()`

```php
patchAdminRolesUpdate($orgId, $roleId, $putAdminOrgRolesUpdateRequest): \LumoAuth\ApiClient\Model\AdminRolesCreateResponse
```

Update an existing role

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string
$putAdminOrgRolesUpdateRequest = new \LumoAuth\ApiClient\Model\PutAdminOrgRolesUpdateRequest(); // \LumoAuth\ApiClient\Model\PutAdminOrgRolesUpdateRequest

try {
    $result = $apiInstance->patchAdminRolesUpdate($orgId, $roleId, $putAdminOrgRolesUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->patchAdminRolesUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |
| **putAdminOrgRolesUpdateRequest** | [**\LumoAuth\ApiClient\Model\PutAdminOrgRolesUpdateRequest**](../Model/PutAdminOrgRolesUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminRolesCreateResponse**](../Model/AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `putAdminRolesUpdate()`

```php
putAdminRolesUpdate($orgId, $roleId, $putAdminOrgRolesUpdateRequest): \LumoAuth\ApiClient\Model\AdminRolesCreateResponse
```

Update an existing role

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminRolesApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$roleId = 'roleId_example'; // string
$putAdminOrgRolesUpdateRequest = new \LumoAuth\ApiClient\Model\PutAdminOrgRolesUpdateRequest(); // \LumoAuth\ApiClient\Model\PutAdminOrgRolesUpdateRequest

try {
    $result = $apiInstance->putAdminRolesUpdate($orgId, $roleId, $putAdminOrgRolesUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminRolesApi->putAdminRolesUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **roleId** | **string**|  | |
| **putAdminOrgRolesUpdateRequest** | [**\LumoAuth\ApiClient\Model\PutAdminOrgRolesUpdateRequest**](../Model/PutAdminOrgRolesUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminRolesCreateResponse**](../Model/AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
