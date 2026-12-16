# LumoAuth\ApiClient\AdminPermissionsApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminPermissionsCreate()**](AdminPermissionsApi.md#adminPermissionsCreate) | **POST** /orgs/{orgId}/api/v1/admin/permissions | Create a custom permission for the organization |
| [**adminPermissionsDelete()**](AdminPermissionsApi.md#adminPermissionsDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/permissions/{permissionId} | Delete a custom permission |
| [**adminPermissionsGet()**](AdminPermissionsApi.md#adminPermissionsGet) | **GET** /orgs/{orgId}/api/v1/admin/permissions/{permissionId} | Get a single permission |
| [**adminPermissionsList()**](AdminPermissionsApi.md#adminPermissionsList) | **GET** /orgs/{orgId}/api/v1/admin/permissions | List all available permissions for the organization |
| [**adminPermissionsUpdate()**](AdminPermissionsApi.md#adminPermissionsUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/permissions/{permissionId} | Update a permission |
| [**adminPermissionsUsage()**](AdminPermissionsApi.md#adminPermissionsUsage) | **GET** /orgs/{orgId}/api/v1/admin/permissions/{permissionId}/usage | Get permission usage (roles assigned to this permission) |
| [**adminScopesCreate()**](AdminPermissionsApi.md#adminScopesCreate) | **POST** /orgs/{orgId}/api/v1/admin/scopes | Create a custom OAuth scope |
| [**adminScopesDelete()**](AdminPermissionsApi.md#adminScopesDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/scopes/{scopeId} | Delete a custom OAuth scope |
| [**adminScopesList()**](AdminPermissionsApi.md#adminScopesList) | **GET** /orgs/{orgId}/api/v1/admin/scopes | List OAuth scopes |


## `adminPermissionsCreate()`

```php
adminPermissionsCreate($orgId, $adminPermissionsCreateRequest): \LumoAuth\ApiClient\Model\AdminPermissionsCreateResponse
```

Create a custom permission for the organization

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminPermissionsCreateRequest = new \LumoAuth\ApiClient\Model\AdminPermissionsCreateRequest(); // \LumoAuth\ApiClient\Model\AdminPermissionsCreateRequest

try {
    $result = $apiInstance->adminPermissionsCreate($orgId, $adminPermissionsCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminPermissionsCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminPermissionsCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminPermissionsCreateRequest**](../Model/AdminPermissionsCreateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPermissionsCreateResponse**](../Model/AdminPermissionsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminPermissionsDelete()`

```php
adminPermissionsDelete($orgId, $permissionId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete a custom permission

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$permissionId = 'permissionId_example'; // string

try {
    $result = $apiInstance->adminPermissionsDelete($orgId, $permissionId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminPermissionsDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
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

## `adminPermissionsGet()`

```php
adminPermissionsGet($orgId, $permissionId): \LumoAuth\ApiClient\Model\AdminPermissionsGetResponse
```

Get a single permission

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$permissionId = 'permissionId_example'; // string

try {
    $result = $apiInstance->adminPermissionsGet($orgId, $permissionId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminPermissionsGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **permissionId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPermissionsGetResponse**](../Model/AdminPermissionsGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminPermissionsList()`

```php
adminPermissionsList($orgId, $page, $limit, $search, $resource, $sortBy, $sortDir): \LumoAuth\ApiClient\Model\AdminPermissionsListResponse
```

List all available permissions for the organization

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$page = 1; // int | Page number.
$limit = 25; // int | Permissions per page (1 to 100).
$search = 'search_example'; // string | Permissions whose name or slug contains this text (case-sensitive).
$resource = 'resource_example'; // string | Only permissions on this resource.
$sortBy = 'name'; // string | Sort field.
$sortDir = 'ASC'; // string | Sort direction.

try {
    $result = $apiInstance->adminPermissionsList($orgId, $page, $limit, $search, $resource, $sortBy, $sortDir);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminPermissionsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **page** | **int**| Page number. | [optional] [default to 1] |
| **limit** | **int**| Permissions per page (1 to 100). | [optional] [default to 25] |
| **search** | **string**| Permissions whose name or slug contains this text (case-sensitive). | [optional] |
| **resource** | **string**| Only permissions on this resource. | [optional] |
| **sortBy** | **string**| Sort field. | [optional] [default to &#39;name&#39;] |
| **sortDir** | **string**| Sort direction. | [optional] [default to &#39;ASC&#39;] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPermissionsListResponse**](../Model/AdminPermissionsListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminPermissionsUpdate()`

```php
adminPermissionsUpdate($orgId, $permissionId, $adminPermissionsUpdateRequest): \LumoAuth\ApiClient\Model\AdminPermissionsCreateResponse
```

Update a permission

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$permissionId = 'permissionId_example'; // string
$adminPermissionsUpdateRequest = new \LumoAuth\ApiClient\Model\AdminPermissionsUpdateRequest(); // \LumoAuth\ApiClient\Model\AdminPermissionsUpdateRequest

try {
    $result = $apiInstance->adminPermissionsUpdate($orgId, $permissionId, $adminPermissionsUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminPermissionsUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **permissionId** | **string**|  | |
| **adminPermissionsUpdateRequest** | [**\LumoAuth\ApiClient\Model\AdminPermissionsUpdateRequest**](../Model/AdminPermissionsUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPermissionsCreateResponse**](../Model/AdminPermissionsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminPermissionsUsage()`

```php
adminPermissionsUsage($orgId, $permissionId): \LumoAuth\ApiClient\Model\AdminPermissionsUsageResponse
```

Get permission usage (roles assigned to this permission)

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$permissionId = 'permissionId_example'; // string

try {
    $result = $apiInstance->adminPermissionsUsage($orgId, $permissionId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminPermissionsUsage: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **permissionId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPermissionsUsageResponse**](../Model/AdminPermissionsUsageResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminScopesCreate()`

```php
adminScopesCreate($orgId, $adminScopesCreateRequest): \LumoAuth\ApiClient\Model\AdminScopesCreateResponse
```

Create a custom OAuth scope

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminScopesCreateRequest = new \LumoAuth\ApiClient\Model\AdminScopesCreateRequest(); // \LumoAuth\ApiClient\Model\AdminScopesCreateRequest

try {
    $result = $apiInstance->adminScopesCreate($orgId, $adminScopesCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminScopesCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminScopesCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminScopesCreateRequest**](../Model/AdminScopesCreateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminScopesCreateResponse**](../Model/AdminScopesCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminScopesDelete()`

```php
adminScopesDelete($orgId, $scopeId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete a custom OAuth scope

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$scopeId = 'scopeId_example'; // string

try {
    $result = $apiInstance->adminScopesDelete($orgId, $scopeId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminScopesDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **scopeId** | **string**|  | |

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

## `adminScopesList()`

```php
adminScopesList($orgId): \LumoAuth\ApiClient\Model\AdminScopesListResponse
```

List OAuth scopes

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminPermissionsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminScopesList($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminPermissionsApi->adminScopesList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminScopesListResponse**](../Model/AdminScopesListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
