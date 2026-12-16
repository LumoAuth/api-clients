# LumoAuth\ApiClient\AdminOAuthClientsApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminClientsCimdCheck()**](AdminOAuthClientsApi.md#adminClientsCimdCheck) | **POST** /orgs/{orgId}/api/v1/admin/clients/cimd/check | Check a Client ID Metadata Document |
| [**adminClientsGetBranding()**](AdminOAuthClientsApi.md#adminClientsGetBranding) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Get an OAuth client&#39;s login and consent page branding |
| [**createAuthorizationDetailsType()**](AdminOAuthClientsApi.md#createAuthorizationDetailsType) | **POST** /orgs/{orgId}/api/v1/admin/authorization-details-types | Create an authorization details type |
| [**createClient()**](AdminOAuthClientsApi.md#createClient) | **POST** /orgs/{orgId}/api/v1/admin/clients | Create an OAuth client |
| [**deleteAuthorizationDetailsType()**](AdminOAuthClientsApi.md#deleteAuthorizationDetailsType) | **DELETE** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Delete an authorization details type |
| [**deleteClient()**](AdminOAuthClientsApi.md#deleteClient) | **DELETE** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Delete an OAuth client |
| [**disableClient()**](AdminOAuthClientsApi.md#disableClient) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/disable | Disable an OAuth client |
| [**enableClient()**](AdminOAuthClientsApi.md#enableClient) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/enable | Enable an OAuth client |
| [**getAuthorizationDetailsType()**](AdminOAuthClientsApi.md#getAuthorizationDetailsType) | **GET** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Get an authorization details type |
| [**getClient()**](AdminOAuthClientsApi.md#getClient) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Get an OAuth client |
| [**listAuthorizationDetailsTypes()**](AdminOAuthClientsApi.md#listAuthorizationDetailsTypes) | **GET** /orgs/{orgId}/api/v1/admin/authorization-details-types | List the organization&#39;s authorization details types |
| [**listClientScopes()**](AdminOAuthClientsApi.md#listClientScopes) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | List the scopes granted to an OAuth client |
| [**listClients()**](AdminOAuthClientsApi.md#listClients) | **GET** /orgs/{orgId}/api/v1/admin/clients | List OAuth clients |
| [**patchAdminClientsUpdateBranding()**](AdminOAuthClientsApi.md#patchAdminClientsUpdateBranding) | **PATCH** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Change keys of an OAuth client&#39;s login and/or consent page branding |
| [**patchClient()**](AdminOAuthClientsApi.md#patchClient) | **PATCH** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client |
| [**putAdminClientsUpdateBranding()**](AdminOAuthClientsApi.md#putAdminClientsUpdateBranding) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Replace an OAuth client&#39;s login and/or consent page branding |
| [**rotateClientSecret()**](AdminOAuthClientsApi.md#rotateClientSecret) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/rotate-secret | Rotate an OAuth client secret |
| [**setClientScopes()**](AdminOAuthClientsApi.md#setClientScopes) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | Replace the scopes granted to an OAuth client |
| [**updateAuthorizationDetailsType()**](AdminOAuthClientsApi.md#updateAuthorizationDetailsType) | **PATCH** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Update an authorization details type (only the fields that are sent change; type cannot change) |
| [**updateClient()**](AdminOAuthClientsApi.md#updateClient) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client (same as PATCH: only the fields that are sent change) |


## `adminClientsCimdCheck()`

```php
adminClientsCimdCheck($orgId, $adminClientsCimdCheckRequest): \LumoAuth\ApiClient\Model\AdminClientsCimdCheckResponse
```

Check a Client ID Metadata Document

Fetches and validates the metadata document at `client_id` exactly as the authorization server does (SSRF guard, domain allow-list, size and content-type limits, schema rules) and returns the effective client: redirect URIs, grant types and scopes after the organization policy is applied, plus what the document asked for that was dropped. Works even while CIMD is switched off for the organization (`enabled: false`), so a document can be validated before the switch is flipped. Nothing is registered or stored. `refresh: true` discards the cached copy first.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminClientsCimdCheckRequest = new \LumoAuth\ApiClient\Model\AdminClientsCimdCheckRequest(); // \LumoAuth\ApiClient\Model\AdminClientsCimdCheckRequest

try {
    $result = $apiInstance->adminClientsCimdCheck($orgId, $adminClientsCimdCheckRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->adminClientsCimdCheck: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminClientsCimdCheckRequest** | [**\LumoAuth\ApiClient\Model\AdminClientsCimdCheckRequest**](../Model/AdminClientsCimdCheckRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminClientsCimdCheckResponse**](../Model/AdminClientsCimdCheckResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminClientsGetBranding()`

```php
adminClientsGetBranding($orgId, $clientId): \LumoAuth\ApiClient\Model\AdminClientsGetBrandingResponse
```

Get an OAuth client's login and consent page branding

Needs `branding.view` and `clients.view`. Login settings use the same keys as the organization branding settings (GET /settings/branding); a missing or null value means \"same as the organization\".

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string

try {
    $result = $apiInstance->adminClientsGetBranding($orgId, $clientId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->adminClientsGetBranding: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminClientsGetBrandingResponse**](../Model/AdminClientsGetBrandingResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `createAuthorizationDetailsType()`

```php
createAuthorizationDetailsType($orgId, $authorizationDetailsTypeWrite): \LumoAuth\ApiClient\Model\CreateAuthorizationDetailsTypeResponse
```

Create an authorization details type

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$authorizationDetailsTypeWrite = new \LumoAuth\ApiClient\Model\AuthorizationDetailsTypeWrite(); // \LumoAuth\ApiClient\Model\AuthorizationDetailsTypeWrite

try {
    $result = $apiInstance->createAuthorizationDetailsType($orgId, $authorizationDetailsTypeWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->createAuthorizationDetailsType: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **authorizationDetailsTypeWrite** | [**\LumoAuth\ApiClient\Model\AuthorizationDetailsTypeWrite**](../Model/AuthorizationDetailsTypeWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CreateAuthorizationDetailsTypeResponse**](../Model/CreateAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `createClient()`

```php
createClient($orgId, $oAuthClientWrite): \LumoAuth\ApiClient\Model\CreateClientResponse
```

Create an OAuth client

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$oAuthClientWrite = new \LumoAuth\ApiClient\Model\OAuthClientWrite(); // \LumoAuth\ApiClient\Model\OAuthClientWrite

try {
    $result = $apiInstance->createClient($orgId, $oAuthClientWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->createClient: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **oAuthClientWrite** | [**\LumoAuth\ApiClient\Model\OAuthClientWrite**](../Model/OAuthClientWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CreateClientResponse**](../Model/CreateClientResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `deleteAuthorizationDetailsType()`

```php
deleteAuthorizationDetailsType($orgId, $typeId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete an authorization details type

Takes the type off every application of the organization. Tokens already issued keep their details until they expire; refreshed tokens no longer carry details of this type.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$typeId = 'typeId_example'; // string

try {
    $result = $apiInstance->deleteAuthorizationDetailsType($orgId, $typeId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->deleteAuthorizationDetailsType: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **typeId** | **string**|  | |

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

## `deleteClient()`

```php
deleteClient($orgId, $clientId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete an OAuth client

Deletes a registered client and revokes its tokens. A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403. A client that registered itself (an external client from a Client ID Metadata Document, or a connection to the LumoAuth MCP server) is never deleted (409): disable it to refuse it in the organization.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string

try {
    $result = $apiInstance->deleteClient($orgId, $clientId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->deleteClient: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |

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

## `disableClient()`

```php
disableClient($orgId, $clientId): \LumoAuth\ApiClient\Model\EnableClientResponse
```

Disable an OAuth client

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string

try {
    $result = $apiInstance->disableClient($orgId, $clientId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->disableClient: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\EnableClientResponse**](../Model/EnableClientResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `enableClient()`

```php
enableClient($orgId, $clientId): \LumoAuth\ApiClient\Model\EnableClientResponse
```

Enable an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string

try {
    $result = $apiInstance->enableClient($orgId, $clientId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->enableClient: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\EnableClientResponse**](../Model/EnableClientResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getAuthorizationDetailsType()`

```php
getAuthorizationDetailsType($orgId, $typeId): \LumoAuth\ApiClient\Model\GetAuthorizationDetailsTypeResponse
```

Get an authorization details type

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$typeId = 'typeId_example'; // string

try {
    $result = $apiInstance->getAuthorizationDetailsType($orgId, $typeId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->getAuthorizationDetailsType: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **typeId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetAuthorizationDetailsTypeResponse**](../Model/GetAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getClient()`

```php
getClient($orgId, $clientId): \LumoAuth\ApiClient\Model\GetClientResponse
```

Get an OAuth client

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string

try {
    $result = $apiInstance->getClient($orgId, $clientId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->getClient: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetClientResponse**](../Model/GetClientResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `listAuthorizationDetailsTypes()`

```php
listAuthorizationDetailsTypes($orgId): \LumoAuth\ApiClient\Model\ListAuthorizationDetailsTypesResponse
```

List the organization's authorization details types

The RFC 9396 authorization details types that the organization's applications may request in a user sign-in (authorization_details). Discovery lists their identifiers as authorization_details_types_supported.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->listAuthorizationDetailsTypes($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->listAuthorizationDetailsTypes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ListAuthorizationDetailsTypesResponse**](../Model/ListAuthorizationDetailsTypesResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `listClientScopes()`

```php
listClientScopes($orgId, $clientId): \LumoAuth\ApiClient\Model\ListClientScopesResponse
```

List the scopes granted to an OAuth client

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string

try {
    $result = $apiInstance->listClientScopes($orgId, $clientId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->listClientScopes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ListClientScopesResponse**](../Model/ListClientScopesResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `listClients()`

```php
listClients($orgId, $page, $limit, $search, $isPublic): \LumoAuth\ApiClient\Model\ListClientsResponse
```

List OAuth clients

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$page = 1; // int | Page number.
$limit = 25; // int | Clients per page (1 to 100).
$search = 'search_example'; // string | Clients whose name or client ID contains this text (case-sensitive).
$isPublic = True; // bool | Only public (`true`) or only confidential (`false`) clients.

try {
    $result = $apiInstance->listClients($orgId, $page, $limit, $search, $isPublic);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->listClients: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **page** | **int**| Page number. | [optional] [default to 1] |
| **limit** | **int**| Clients per page (1 to 100). | [optional] [default to 25] |
| **search** | **string**| Clients whose name or client ID contains this text (case-sensitive). | [optional] |
| **isPublic** | **bool**| Only public (&#x60;true&#x60;) or only confidential (&#x60;false&#x60;) clients. | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\ListClientsResponse**](../Model/ListClientsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `patchAdminClientsUpdateBranding()`

```php
patchAdminClientsUpdateBranding($orgId, $clientId, $adminClientsGetBrandingResponseData): \LumoAuth\ApiClient\Model\PatchAdminClientsUpdateBrandingResponse
```

Change keys of an OAuth client's login and/or consent page branding

Needs `branding.edit` and `clients.edit`, as the Branding tab of the application in the portal does.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string
$adminClientsGetBrandingResponseData = new \LumoAuth\ApiClient\Model\AdminClientsGetBrandingResponseData(); // \LumoAuth\ApiClient\Model\AdminClientsGetBrandingResponseData

try {
    $result = $apiInstance->patchAdminClientsUpdateBranding($orgId, $clientId, $adminClientsGetBrandingResponseData);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->patchAdminClientsUpdateBranding: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |
| **adminClientsGetBrandingResponseData** | [**\LumoAuth\ApiClient\Model\AdminClientsGetBrandingResponseData**](../Model/AdminClientsGetBrandingResponseData.md)|  | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\PatchAdminClientsUpdateBrandingResponse**](../Model/PatchAdminClientsUpdateBrandingResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `patchClient()`

```php
patchClient($orgId, $clientId, $oAuthClientWrite): \LumoAuth\ApiClient\Model\UpdateClientResponse
```

Update an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string
$oAuthClientWrite = new \LumoAuth\ApiClient\Model\OAuthClientWrite(); // \LumoAuth\ApiClient\Model\OAuthClientWrite

try {
    $result = $apiInstance->patchClient($orgId, $clientId, $oAuthClientWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->patchClient: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |
| **oAuthClientWrite** | [**\LumoAuth\ApiClient\Model\OAuthClientWrite**](../Model/OAuthClientWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\UpdateClientResponse**](../Model/UpdateClientResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `putAdminClientsUpdateBranding()`

```php
putAdminClientsUpdateBranding($orgId, $clientId, $putAdminClientsUpdateBrandingRequest): \LumoAuth\ApiClient\Model\PutAdminClientsUpdateBrandingResponse
```

Replace an OAuth client's login and/or consent page branding

Needs `branding.edit` and `clients.edit`, as the Branding tab of the application in the portal does.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string
$putAdminClientsUpdateBrandingRequest = new \LumoAuth\ApiClient\Model\PutAdminClientsUpdateBrandingRequest(); // \LumoAuth\ApiClient\Model\PutAdminClientsUpdateBrandingRequest

try {
    $result = $apiInstance->putAdminClientsUpdateBranding($orgId, $clientId, $putAdminClientsUpdateBrandingRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->putAdminClientsUpdateBranding: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |
| **putAdminClientsUpdateBrandingRequest** | [**\LumoAuth\ApiClient\Model\PutAdminClientsUpdateBrandingRequest**](../Model/PutAdminClientsUpdateBrandingRequest.md)|  | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\PutAdminClientsUpdateBrandingResponse**](../Model/PutAdminClientsUpdateBrandingResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `rotateClientSecret()`

```php
rotateClientSecret($orgId, $clientId): \LumoAuth\ApiClient\Model\RotateClientSecretResponse
```

Rotate an OAuth client secret

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string

try {
    $result = $apiInstance->rotateClientSecret($orgId, $clientId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->rotateClientSecret: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\RotateClientSecretResponse**](../Model/RotateClientSecretResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `setClientScopes()`

```php
setClientScopes($orgId, $clientId, $setClientScopesRequest): \LumoAuth\ApiClient\Model\SetClientScopesResponse
```

Replace the scopes granted to an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403. Adding such a scope needs the same standing.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string
$setClientScopesRequest = new \LumoAuth\ApiClient\Model\SetClientScopesRequest(); // \LumoAuth\ApiClient\Model\SetClientScopesRequest

try {
    $result = $apiInstance->setClientScopes($orgId, $clientId, $setClientScopesRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->setClientScopes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |
| **setClientScopesRequest** | [**\LumoAuth\ApiClient\Model\SetClientScopesRequest**](../Model/SetClientScopesRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\SetClientScopesResponse**](../Model/SetClientScopesResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `updateAuthorizationDetailsType()`

```php
updateAuthorizationDetailsType($orgId, $typeId, $authorizationDetailsTypeWrite): \LumoAuth\ApiClient\Model\CreateAuthorizationDetailsTypeResponse
```

Update an authorization details type (only the fields that are sent change; type cannot change)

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$typeId = 'typeId_example'; // string
$authorizationDetailsTypeWrite = new \LumoAuth\ApiClient\Model\AuthorizationDetailsTypeWrite(); // \LumoAuth\ApiClient\Model\AuthorizationDetailsTypeWrite

try {
    $result = $apiInstance->updateAuthorizationDetailsType($orgId, $typeId, $authorizationDetailsTypeWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->updateAuthorizationDetailsType: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **typeId** | **string**|  | |
| **authorizationDetailsTypeWrite** | [**\LumoAuth\ApiClient\Model\AuthorizationDetailsTypeWrite**](../Model/AuthorizationDetailsTypeWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CreateAuthorizationDetailsTypeResponse**](../Model/CreateAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `updateClient()`

```php
updateClient($orgId, $clientId, $oAuthClientWrite): \LumoAuth\ApiClient\Model\UpdateClientResponse
```

Update an OAuth client (same as PATCH: only the fields that are sent change)

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminOAuthClientsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$clientId = 'clientId_example'; // string
$oAuthClientWrite = new \LumoAuth\ApiClient\Model\OAuthClientWrite(); // \LumoAuth\ApiClient\Model\OAuthClientWrite

try {
    $result = $apiInstance->updateClient($orgId, $clientId, $oAuthClientWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminOAuthClientsApi->updateClient: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **clientId** | **string**|  | |
| **oAuthClientWrite** | [**\LumoAuth\ApiClient\Model\OAuthClientWrite**](../Model/OAuthClientWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\UpdateClientResponse**](../Model/UpdateClientResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
