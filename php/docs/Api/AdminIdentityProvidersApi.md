# LumoAuth\ApiClient\AdminIdentityProvidersApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminSocialProvidersAvailable()**](AdminIdentityProvidersApi.md#adminSocialProvidersAvailable) | **GET** /orgs/{orgId}/api/v1/admin/social-providers/available | List the available social login provider types |
| [**adminSocialProvidersCallbackUrls()**](AdminIdentityProvidersApi.md#adminSocialProvidersCallbackUrls) | **GET** /orgs/{orgId}/api/v1/admin/social-providers/callback-urls | Get the OAuth callback URL of every configured provider |
| [**adminSocialProvidersCreate()**](AdminIdentityProvidersApi.md#adminSocialProvidersCreate) | **POST** /orgs/{orgId}/api/v1/admin/social-providers | Create a social login provider |
| [**adminSocialProvidersDelete()**](AdminIdentityProvidersApi.md#adminSocialProvidersDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/social-providers/{providerId} | Delete a social login provider |
| [**adminSocialProvidersDisable()**](AdminIdentityProvidersApi.md#adminSocialProvidersDisable) | **POST** /orgs/{orgId}/api/v1/admin/social-providers/{providerId}/disable | Disable a social login provider |
| [**adminSocialProvidersEnable()**](AdminIdentityProvidersApi.md#adminSocialProvidersEnable) | **POST** /orgs/{orgId}/api/v1/admin/social-providers/{providerId}/enable | Enable a social login provider |
| [**adminSocialProvidersGet()**](AdminIdentityProvidersApi.md#adminSocialProvidersGet) | **GET** /orgs/{orgId}/api/v1/admin/social-providers/{providerId} | Get a social login provider |
| [**adminSocialProvidersList()**](AdminIdentityProvidersApi.md#adminSocialProvidersList) | **GET** /orgs/{orgId}/api/v1/admin/social-providers | List social login providers |
| [**adminSocialProvidersTypes()**](AdminIdentityProvidersApi.md#adminSocialProvidersTypes) | **GET** /orgs/{orgId}/api/v1/admin/social-providers/types | List the available social login provider types |
| [**patchAdminSocialProvidersUpdate()**](AdminIdentityProvidersApi.md#patchAdminSocialProvidersUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/social-providers/{providerId} | Update a social login provider |
| [**putAdminSocialProvidersUpdate()**](AdminIdentityProvidersApi.md#putAdminSocialProvidersUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/social-providers/{providerId} | Create or replace a social login provider |


## `adminSocialProvidersAvailable()`

```php
adminSocialProvidersAvailable($orgId): \LumoAuth\ApiClient\Model\AdminSocialProvidersAvailableResponse
```

List the available social login provider types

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminSocialProvidersAvailable($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersAvailable: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersAvailableResponse**](../Model/AdminSocialProvidersAvailableResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminSocialProvidersCallbackUrls()`

```php
adminSocialProvidersCallbackUrls($orgId): \LumoAuth\ApiClient\Model\AdminSocialProvidersCallbackUrlsResponse
```

Get the OAuth callback URL of every configured provider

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminSocialProvidersCallbackUrls($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersCallbackUrls: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersCallbackUrlsResponse**](../Model/AdminSocialProvidersCallbackUrlsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminSocialProvidersCreate()`

```php
adminSocialProvidersCreate($orgId, $adminSocialProvidersCreateRequest): \LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse
```

Create a social login provider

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminSocialProvidersCreateRequest = new \LumoAuth\ApiClient\Model\AdminSocialProvidersCreateRequest(); // \LumoAuth\ApiClient\Model\AdminSocialProvidersCreateRequest | An unknown field is refused with 400.

try {
    $result = $apiInstance->adminSocialProvidersCreate($orgId, $adminSocialProvidersCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminSocialProvidersCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminSocialProvidersCreateRequest**](../Model/AdminSocialProvidersCreateRequest.md)| An unknown field is refused with 400. | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse**](../Model/AdminSocialProvidersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminSocialProvidersDelete()`

```php
adminSocialProvidersDelete($orgId, $providerId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete a social login provider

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$providerId = 'providerId_example'; // string

try {
    $result = $apiInstance->adminSocialProvidersDelete($orgId, $providerId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **providerId** | **string**|  | |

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

## `adminSocialProvidersDisable()`

```php
adminSocialProvidersDisable($orgId, $providerId): \LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse
```

Disable a social login provider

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$providerId = 'providerId_example'; // string

try {
    $result = $apiInstance->adminSocialProvidersDisable($orgId, $providerId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersDisable: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **providerId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse**](../Model/AdminSocialProvidersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminSocialProvidersEnable()`

```php
adminSocialProvidersEnable($orgId, $providerId): \LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse
```

Enable a social login provider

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$providerId = 'providerId_example'; // string

try {
    $result = $apiInstance->adminSocialProvidersEnable($orgId, $providerId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersEnable: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **providerId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse**](../Model/AdminSocialProvidersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminSocialProvidersGet()`

```php
adminSocialProvidersGet($orgId, $providerId): \LumoAuth\ApiClient\Model\AdminSocialProvidersGetResponse
```

Get a social login provider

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$providerId = 'providerId_example'; // string

try {
    $result = $apiInstance->adminSocialProvidersGet($orgId, $providerId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **providerId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersGetResponse**](../Model/AdminSocialProvidersGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminSocialProvidersList()`

```php
adminSocialProvidersList($orgId, $page, $limit, $enabled, $provider, $sortBy, $sortDir): \LumoAuth\ApiClient\Model\AdminSocialProvidersListResponse
```

List social login providers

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$page = 1; // int | Page number.
$limit = 25; // int | Providers per page (1 to 100).
$enabled = True; // bool | Only enabled (`true`) or disabled (`false`) providers.
$provider = 'provider_example'; // string | Only the provider with this key, for example `google`.
$sortBy = 'sortBy_example'; // string | Sort field.
$sortDir = 'ASC'; // string | Sort direction. Used only together with sortBy.

try {
    $result = $apiInstance->adminSocialProvidersList($orgId, $page, $limit, $enabled, $provider, $sortBy, $sortDir);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **page** | **int**| Page number. | [optional] [default to 1] |
| **limit** | **int**| Providers per page (1 to 100). | [optional] [default to 25] |
| **enabled** | **bool**| Only enabled (&#x60;true&#x60;) or disabled (&#x60;false&#x60;) providers. | [optional] |
| **provider** | **string**| Only the provider with this key, for example &#x60;google&#x60;. | [optional] |
| **sortBy** | **string**| Sort field. | [optional] |
| **sortDir** | **string**| Sort direction. Used only together with sortBy. | [optional] [default to &#39;ASC&#39;] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersListResponse**](../Model/AdminSocialProvidersListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminSocialProvidersTypes()`

```php
adminSocialProvidersTypes($orgId): \LumoAuth\ApiClient\Model\AdminSocialProvidersAvailableResponse
```

List the available social login provider types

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminSocialProvidersTypes($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->adminSocialProvidersTypes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersAvailableResponse**](../Model/AdminSocialProvidersAvailableResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `patchAdminSocialProvidersUpdate()`

```php
patchAdminSocialProvidersUpdate($orgId, $providerId, $putAdminSocialProvidersUpdateRequest): \LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse
```

Update a social login provider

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$providerId = 'providerId_example'; // string
$putAdminSocialProvidersUpdateRequest = new \LumoAuth\ApiClient\Model\PutAdminSocialProvidersUpdateRequest(); // \LumoAuth\ApiClient\Model\PutAdminSocialProvidersUpdateRequest | Only the fields that are sent change. An unknown field is refused with 400.

try {
    $result = $apiInstance->patchAdminSocialProvidersUpdate($orgId, $providerId, $putAdminSocialProvidersUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->patchAdminSocialProvidersUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **providerId** | **string**|  | |
| **putAdminSocialProvidersUpdateRequest** | [**\LumoAuth\ApiClient\Model\PutAdminSocialProvidersUpdateRequest**](../Model/PutAdminSocialProvidersUpdateRequest.md)| Only the fields that are sent change. An unknown field is refused with 400. | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse**](../Model/AdminSocialProvidersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `putAdminSocialProvidersUpdate()`

```php
putAdminSocialProvidersUpdate($orgId, $providerId, $putAdminSocialProvidersUpdateRequest): \LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse
```

Create or replace a social login provider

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminIdentityProvidersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$providerId = 'providerId_example'; // string
$putAdminSocialProvidersUpdateRequest = new \LumoAuth\ApiClient\Model\PutAdminSocialProvidersUpdateRequest(); // \LumoAuth\ApiClient\Model\PutAdminSocialProvidersUpdateRequest | Only the fields that are sent change. An unknown field is refused with 400.

try {
    $result = $apiInstance->putAdminSocialProvidersUpdate($orgId, $providerId, $putAdminSocialProvidersUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminIdentityProvidersApi->putAdminSocialProvidersUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **providerId** | **string**|  | |
| **putAdminSocialProvidersUpdateRequest** | [**\LumoAuth\ApiClient\Model\PutAdminSocialProvidersUpdateRequest**](../Model/PutAdminSocialProvidersUpdateRequest.md)| Only the fields that are sent change. An unknown field is refused with 400. | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminSocialProvidersCreateResponse**](../Model/AdminSocialProvidersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
