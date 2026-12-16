# LumoAuth\ApiClient\AdminCrossAppAccessApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminCrossAppAccessClientGet()**](AdminCrossAppAccessApi.md#adminCrossAppAccessClientGet) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client |
| [**adminCrossAppAccessClientUpdate()**](AdminCrossAppAccessApi.md#adminCrossAppAccessClientUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change) |
| [**adminCrossAppAccessIssuersCreate()**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersCreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access |
| [**adminCrossAppAccessIssuersDelete()**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access |
| [**adminCrossAppAccessIssuersGet()**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersGet) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access |
| [**adminCrossAppAccessIssuersList()**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersList) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access |
| [**adminCrossAppAccessIssuersUpdate()**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change) |
| [**adminCrossAppAccessPoliciesCreate()**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesCreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy |
| [**adminCrossAppAccessPoliciesDelete()**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy |
| [**adminCrossAppAccessPoliciesGet()**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesGet) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy |
| [**adminCrossAppAccessPoliciesList()**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesList) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies |
| [**adminCrossAppAccessPoliciesUpdate()**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change) |


## `adminCrossAppAccessClientGet()`

```php
adminCrossAppAccessClientGet($orgId, $clientId): \LumoAuth\ApiClient\Model\AdminCrossAppAccessClientGetResponse
```

Get the Cross App Access flags of an OAuth client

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string

try {
    $result = $apiInstance->adminCrossAppAccessClientGet($orgId, $clientId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessClientGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessClientGetResponse**](../Model/AdminCrossAppAccessClientGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessClientUpdate()`

```php
adminCrossAppAccessClientUpdate($orgId, $clientId, $crossAppAccessClientWrite): \LumoAuth\ApiClient\Model\AdminCrossAppAccessClientUpdateResponse
```

Set the Cross App Access flags of an OAuth client (only the fields that are sent change)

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string
$crossAppAccessClientWrite = new \LumoAuth\ApiClient\Model\CrossAppAccessClientWrite(); // \LumoAuth\ApiClient\Model\CrossAppAccessClientWrite

try {
    $result = $apiInstance->adminCrossAppAccessClientUpdate($orgId, $clientId, $crossAppAccessClientWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessClientUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |
| **crossAppAccessClientWrite** | [**\LumoAuth\ApiClient\Model\CrossAppAccessClientWrite**](../Model/CrossAppAccessClientWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessClientUpdateResponse**](../Model/AdminCrossAppAccessClientUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessIssuersCreate()`

```php
adminCrossAppAccessIssuersCreate($orgId, $crossAppAccessIssuerWrite): \LumoAuth\ApiClient\Model\AdminCrossAppAccessIssuersCreateResponse
```

Register a trusted issuer of Cross App Access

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$crossAppAccessIssuerWrite = new \LumoAuth\ApiClient\Model\CrossAppAccessIssuerWrite(); // \LumoAuth\ApiClient\Model\CrossAppAccessIssuerWrite

try {
    $result = $apiInstance->adminCrossAppAccessIssuersCreate($orgId, $crossAppAccessIssuerWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessIssuersCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **crossAppAccessIssuerWrite** | [**\LumoAuth\ApiClient\Model\CrossAppAccessIssuerWrite**](../Model/CrossAppAccessIssuerWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessIssuersCreateResponse**](../Model/AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessIssuersDelete()`

```php
adminCrossAppAccessIssuersDelete($orgId, $issuerId): \LumoAuth\ApiClient\Model\MessageResponse
```

Remove a trusted issuer of Cross App Access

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$issuerId = 'issuerId_example'; // string

try {
    $result = $apiInstance->adminCrossAppAccessIssuersDelete($orgId, $issuerId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessIssuersDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **issuerId** | **string**|  | |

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

## `adminCrossAppAccessIssuersGet()`

```php
adminCrossAppAccessIssuersGet($orgId, $issuerId): \LumoAuth\ApiClient\Model\AdminCrossAppAccessIssuersGetResponse
```

Get a trusted issuer of Cross App Access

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$issuerId = 'issuerId_example'; // string

try {
    $result = $apiInstance->adminCrossAppAccessIssuersGet($orgId, $issuerId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessIssuersGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **issuerId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessIssuersGetResponse**](../Model/AdminCrossAppAccessIssuersGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessIssuersList()`

```php
adminCrossAppAccessIssuersList($orgId): \LumoAuth\ApiClient\Model\AdminCrossAppAccessIssuersListResponse
```

List the trusted issuers of Cross App Access

The external identity providers whose identity assertions the organization accepts, newest first.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminCrossAppAccessIssuersList($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessIssuersList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessIssuersListResponse**](../Model/AdminCrossAppAccessIssuersListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessIssuersUpdate()`

```php
adminCrossAppAccessIssuersUpdate($orgId, $issuerId, $crossAppAccessIssuerWrite): \LumoAuth\ApiClient\Model\AdminCrossAppAccessIssuersCreateResponse
```

Update a trusted issuer of Cross App Access (only the fields that are sent change)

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$issuerId = 'issuerId_example'; // string
$crossAppAccessIssuerWrite = new \LumoAuth\ApiClient\Model\CrossAppAccessIssuerWrite(); // \LumoAuth\ApiClient\Model\CrossAppAccessIssuerWrite

try {
    $result = $apiInstance->adminCrossAppAccessIssuersUpdate($orgId, $issuerId, $crossAppAccessIssuerWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessIssuersUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **issuerId** | **string**|  | |
| **crossAppAccessIssuerWrite** | [**\LumoAuth\ApiClient\Model\CrossAppAccessIssuerWrite**](../Model/CrossAppAccessIssuerWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessIssuersCreateResponse**](../Model/AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessPoliciesCreate()`

```php
adminCrossAppAccessPoliciesCreate($orgId, $crossAppAccessPolicyWrite): \LumoAuth\ApiClient\Model\AdminCrossAppAccessPoliciesCreateResponse
```

Create a Cross App Access grant policy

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$crossAppAccessPolicyWrite = new \LumoAuth\ApiClient\Model\CrossAppAccessPolicyWrite(); // \LumoAuth\ApiClient\Model\CrossAppAccessPolicyWrite

try {
    $result = $apiInstance->adminCrossAppAccessPoliciesCreate($orgId, $crossAppAccessPolicyWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessPoliciesCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **crossAppAccessPolicyWrite** | [**\LumoAuth\ApiClient\Model\CrossAppAccessPolicyWrite**](../Model/CrossAppAccessPolicyWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessPoliciesCreateResponse**](../Model/AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessPoliciesDelete()`

```php
adminCrossAppAccessPoliciesDelete($orgId, $policyId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete a Cross App Access grant policy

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$policyId = 'policyId_example'; // string

try {
    $result = $apiInstance->adminCrossAppAccessPoliciesDelete($orgId, $policyId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessPoliciesDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **policyId** | **string**|  | |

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

## `adminCrossAppAccessPoliciesGet()`

```php
adminCrossAppAccessPoliciesGet($orgId, $policyId): \LumoAuth\ApiClient\Model\AdminCrossAppAccessPoliciesGetResponse
```

Get a Cross App Access grant policy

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$policyId = 'policyId_example'; // string

try {
    $result = $apiInstance->adminCrossAppAccessPoliciesGet($orgId, $policyId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessPoliciesGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **policyId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessPoliciesGetResponse**](../Model/AdminCrossAppAccessPoliciesGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessPoliciesList()`

```php
adminCrossAppAccessPoliciesList($orgId): \LumoAuth\ApiClient\Model\AdminCrossAppAccessPoliciesListResponse
```

List the Cross App Access grant policies

Which application may obtain identity assertions for which authorization server, newest first.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminCrossAppAccessPoliciesList($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessPoliciesList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessPoliciesListResponse**](../Model/AdminCrossAppAccessPoliciesListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminCrossAppAccessPoliciesUpdate()`

```php
adminCrossAppAccessPoliciesUpdate($orgId, $policyId, $crossAppAccessPolicyWrite): \LumoAuth\ApiClient\Model\AdminCrossAppAccessPoliciesCreateResponse
```

Update a Cross App Access grant policy (only the fields that are sent change)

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminCrossAppAccessApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$policyId = 'policyId_example'; // string
$crossAppAccessPolicyWrite = new \LumoAuth\ApiClient\Model\CrossAppAccessPolicyWrite(); // \LumoAuth\ApiClient\Model\CrossAppAccessPolicyWrite

try {
    $result = $apiInstance->adminCrossAppAccessPoliciesUpdate($orgId, $policyId, $crossAppAccessPolicyWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminCrossAppAccessApi->adminCrossAppAccessPoliciesUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **policyId** | **string**|  | |
| **crossAppAccessPolicyWrite** | [**\LumoAuth\ApiClient\Model\CrossAppAccessPolicyWrite**](../Model/CrossAppAccessPolicyWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminCrossAppAccessPoliciesCreateResponse**](../Model/AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
