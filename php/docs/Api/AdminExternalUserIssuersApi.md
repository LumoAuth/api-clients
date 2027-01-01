# LumoAuth\ApiClient\AdminExternalUserIssuersApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**checkExternalUserToken()**](AdminExternalUserIssuersApi.md#checkExternalUserToken) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers/check | Check a token of an identity provider |
| [**createExternalUserIssuer()**](AdminExternalUserIssuersApi.md#createExternalUserIssuer) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers | Register an identity provider for users |
| [**deleteExternalUserIssuer()**](AdminExternalUserIssuersApi.md#deleteExternalUserIssuer) | **DELETE** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Remove a registered identity provider for users |
| [**getExternalUserIssuer()**](AdminExternalUserIssuersApi.md#getExternalUserIssuer) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Get a registered identity provider for users |
| [**listExternalUserIssuers()**](AdminExternalUserIssuersApi.md#listExternalUserIssuers) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers | List the registered identity providers for users |
| [**updateExternalUserIssuer()**](AdminExternalUserIssuersApi.md#updateExternalUserIssuer) | **PATCH** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Change a registered identity provider for users |


## `checkExternalUserToken()`

```php
checkExternalUserToken($orgId, $checkExternalUserTokenRequest): \LumoAuth\ApiClient\Model\AdminAgentsGetResponse
```

Check a token of an identity provider

Runs the checks that the token endpoint makes on a token of a registered identity provider and reports each one. Nothing is stored or changed, no account is created, and the token is not logged. Use a token of a test user. At most 20 checks per minute for one caller.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminExternalUserIssuersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$checkExternalUserTokenRequest = new \LumoAuth\ApiClient\Model\CheckExternalUserTokenRequest(); // \LumoAuth\ApiClient\Model\CheckExternalUserTokenRequest

try {
    $result = $apiInstance->checkExternalUserToken($orgId, $checkExternalUserTokenRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminExternalUserIssuersApi->checkExternalUserToken: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **checkExternalUserTokenRequest** | [**\LumoAuth\ApiClient\Model\CheckExternalUserTokenRequest**](../Model/CheckExternalUserTokenRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsGetResponse**](../Model/AdminAgentsGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `createExternalUserIssuer()`

```php
createExternalUserIssuer($orgId, $createExternalUserIssuerRequest): \LumoAuth\ApiClient\Model\CreateExternalUserIssuerResponse
```

Register an identity provider for users

Registers an outside issuer whose tokens prove which user an agent acts for. From then on an agent on the list can exchange a token of that issuer at the token endpoint. The plan sets how many registrations an organization may have. A call with a user token needs a sign-in in the last 10 minutes.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminExternalUserIssuersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$createExternalUserIssuerRequest = new \LumoAuth\ApiClient\Model\CreateExternalUserIssuerRequest(); // \LumoAuth\ApiClient\Model\CreateExternalUserIssuerRequest

try {
    $result = $apiInstance->createExternalUserIssuer($orgId, $createExternalUserIssuerRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminExternalUserIssuersApi->createExternalUserIssuer: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **createExternalUserIssuerRequest** | [**\LumoAuth\ApiClient\Model\CreateExternalUserIssuerRequest**](../Model/CreateExternalUserIssuerRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CreateExternalUserIssuerResponse**](../Model/CreateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `deleteExternalUserIssuer()`

```php
deleteExternalUserIssuer($orgId, $id): \LumoAuth\ApiClient\Model\DeleteExternalUserIssuerResponse
```

Remove a registered identity provider for users

The token endpoint refuses the tokens of this issuer from now on, and the tokens that agents hold for its users are ended. The accounts stay in the users list: no agent can get a token for them, and they cannot sign in. A later registration of the same issuer creates new accounts. A call with a user token needs a sign-in in the last 10 minutes.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminExternalUserIssuersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$id = 'id_example'; // string

try {
    $result = $apiInstance->deleteExternalUserIssuer($orgId, $id);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminExternalUserIssuersApi->deleteExternalUserIssuer: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **id** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\DeleteExternalUserIssuerResponse**](../Model/DeleteExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getExternalUserIssuer()`

```php
getExternalUserIssuer($orgId, $id): \LumoAuth\ApiClient\Model\CreateExternalUserIssuerResponse
```

Get a registered identity provider for users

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminExternalUserIssuersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$id = 'id_example'; // string

try {
    $result = $apiInstance->getExternalUserIssuer($orgId, $id);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminExternalUserIssuersApi->getExternalUserIssuer: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **id** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CreateExternalUserIssuerResponse**](../Model/CreateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `listExternalUserIssuers()`

```php
listExternalUserIssuers($orgId): \LumoAuth\ApiClient\Model\ListExternalUserIssuersResponse
```

List the registered identity providers for users

Every registration of the organization, newest first, each with the number of accounts that it has created.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminExternalUserIssuersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->listExternalUserIssuers($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminExternalUserIssuersApi->listExternalUserIssuers: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ListExternalUserIssuersResponse**](../Model/ListExternalUserIssuersResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `updateExternalUserIssuer()`

```php
updateExternalUserIssuer($orgId, $id, $updateExternalUserIssuerRequest): \LumoAuth\ApiClient\Model\UpdateExternalUserIssuerResponse
```

Change a registered identity provider for users

Changes the fields that you send; the others keep their value. The issuer cannot be changed. A change of the keys, audiences, authorized parties, required claims or scopes, and switching the registration off, end the tokens that agents hold for its users. Removing an agent ends the tokens of that agent. Switching a registration on needs the plan feature; every other change does not. A call with a user token needs a sign-in in the last 10 minutes.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminExternalUserIssuersApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$id = 'id_example'; // string
$updateExternalUserIssuerRequest = new \LumoAuth\ApiClient\Model\UpdateExternalUserIssuerRequest(); // \LumoAuth\ApiClient\Model\UpdateExternalUserIssuerRequest

try {
    $result = $apiInstance->updateExternalUserIssuer($orgId, $id, $updateExternalUserIssuerRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminExternalUserIssuersApi->updateExternalUserIssuer: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **id** | **string**|  | |
| **updateExternalUserIssuerRequest** | [**\LumoAuth\ApiClient\Model\UpdateExternalUserIssuerRequest**](../Model/UpdateExternalUserIssuerRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\UpdateExternalUserIssuerResponse**](../Model/UpdateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
