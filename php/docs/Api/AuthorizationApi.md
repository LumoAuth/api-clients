# LumoAuth\ApiClient\AuthorizationApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**abacUserAttributes()**](AuthorizationApi.md#abacUserAttributes) | **GET** /orgs/{orgId}/api/v1/abac/users/{userId}/attributes | The ABAC attributes of a user |
| [**checkAbac()**](AuthorizationApi.md#checkAbac) | **POST** /orgs/{orgId}/api/v1/abac/check | Evaluate an ABAC policy decision for the caller |
| [**checkAbacBulk()**](AuthorizationApi.md#checkAbacBulk) | **POST** /orgs/{orgId}/api/v1/abac/check-bulk | Evaluate up to 100 ABAC checks for the caller in one call |
| [**checkAllPermissions()**](AuthorizationApi.md#checkAllPermissions) | **POST** /api/v1/authz/check-all | Check whether the subject holds all of the permissions |
| [**checkAnyPermission()**](AuthorizationApi.md#checkAnyPermission) | **POST** /api/v1/authz/check-any | Check whether the subject holds any of the permissions |
| [**checkPermission()**](AuthorizationApi.md#checkPermission) | **POST** /api/v1/authz/check | Check one permission |
| [**checkPermissionsBulk()**](AuthorizationApi.md#checkPermissionsBulk) | **POST** /api/v1/authz/check-bulk | Check up to 100 permissions in one call |
| [**checkRelation()**](AuthorizationApi.md#checkRelation) | **POST** /api/v1/authz/zanzibar/check | Zanzibar relationship check |
| [**checkRelationScoped()**](AuthorizationApi.md#checkRelationScoped) | **POST** /orgs/{orgId}/api/v1/zanzibar/check | Zanzibar relationship check |
| [**evaluate()**](AuthorizationApi.md#evaluate) | **POST** /api/v1/authz/v1/evaluation | AuthZEN 1.0 access evaluation |
| [**evaluateBatch()**](AuthorizationApi.md#evaluateBatch) | **POST** /api/v1/authz/v1/evaluations | AuthZEN 1.0 boxcarred access evaluations |
| [**expandRelation()**](AuthorizationApi.md#expandRelation) | **POST** /api/v1/authz/zanzibar/expand | Zanzibar-style userset expansion: every subject that satisfies &#x60;object#relation&#x60;, as a tree that mirrors the namespace rewrites. |
| [**expandRelationScoped()**](AuthorizationApi.md#expandRelationScoped) | **POST** /orgs/{orgId}/api/v1/zanzibar/expand | Zanzibar Expand: the userset tree of every subject satisfying &#x60;object#relation&#x60;. Always reveals other subjects, so it requires the oracle privilege (&#x60;authz.check&#x60; permission or &#x60;authz:check&#x60; scope). |
| [**getMyAttributes()**](AuthorizationApi.md#getMyAttributes) | **GET** /orgs/{orgId}/api/v1/abac/my-attributes | The caller&#39;s ABAC subject attributes |
| [**getResourceAttributes()**](AuthorizationApi.md#getResourceAttributes) | **GET** /orgs/{orgId}/api/v1/abac/resources/{resourceType}/{resourceId}/attributes | Attributes stored for a resource |
| [**listAttributeDefinitions()**](AuthorizationApi.md#listAttributeDefinitions) | **GET** /orgs/{orgId}/api/v1/abac/attribute-definitions | Attribute definitions available to the organization |
| [**listPermissions()**](AuthorizationApi.md#listPermissions) | **GET** /api/v1/authz/permissions | List the caller&#39;s effective permissions |
| [**setResourceAttribute()**](AuthorizationApi.md#setResourceAttribute) | **PUT** /orgs/{orgId}/api/v1/abac/resources/{resourceType}/{resourceId}/attributes/{attributeSlug} | Set a resource attribute |
| [**setUserAttribute()**](AuthorizationApi.md#setUserAttribute) | **PUT** /orgs/{orgId}/api/v1/abac/users/{userId}/attributes/{attributeSlug} | Set a user attribute |


## `abacUserAttributes()`

```php
abacUserAttributes($orgId, $userId): \LumoAuth\ApiClient\Model\AbacUserAttributesResponse
```

The ABAC attributes of a user

The values that policies read for this user: the same shape as `my-attributes`. Needs `abac.view` (or `abac.manage`) and `users.view`. A credential needs the scope `admin:users:read` besides `abac:read`.

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$userId = 'userId_example'; // string

try {
    $result = $apiInstance->abacUserAttributes($orgId, $userId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->abacUserAttributes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **userId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AbacUserAttributesResponse**](../Model/AbacUserAttributesResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `checkAbac()`

```php
checkAbac($orgId, $checkAbacRequest): \LumoAuth\ApiClient\Model\CheckAbacResponse
```

Evaluate an ABAC policy decision for the caller

POST /api/v1/abac/check Body: {   resourceType: string,   action: string,   resourceId?: string,   environment?: { ip?: string, userAgent?: string, ... } }  Returns: { allowed: boolean, reason: string, matchedPolicies: [...] }

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$checkAbacRequest = new \LumoAuth\ApiClient\Model\CheckAbacRequest(); // \LumoAuth\ApiClient\Model\CheckAbacRequest

try {
    $result = $apiInstance->checkAbac($orgId, $checkAbacRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->checkAbac: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **checkAbacRequest** | [**\LumoAuth\ApiClient\Model\CheckAbacRequest**](../Model/CheckAbacRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CheckAbacResponse**](../Model/CheckAbacResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `checkAbacBulk()`

```php
checkAbacBulk($orgId, $checkAbacBulkRequest): \LumoAuth\ApiClient\Model\CheckAbacBulkResponse
```

Evaluate up to 100 ABAC checks for the caller in one call

POST /api/v1/abac/check-bulk Body: {   checks: [     { resourceType: string, action: string, resourceId?: string },     ...   ],   environment?: { ... } }

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$checkAbacBulkRequest = new \LumoAuth\ApiClient\Model\CheckAbacBulkRequest(); // \LumoAuth\ApiClient\Model\CheckAbacBulkRequest

try {
    $result = $apiInstance->checkAbacBulk($orgId, $checkAbacBulkRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->checkAbacBulk: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **checkAbacBulkRequest** | [**\LumoAuth\ApiClient\Model\CheckAbacBulkRequest**](../Model/CheckAbacBulkRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CheckAbacBulkResponse**](../Model/CheckAbacBulkResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `checkAllPermissions()`

```php
checkAllPermissions($checkPermissionsBulkRequest): \LumoAuth\ApiClient\Model\CheckAnyPermissionResponse
```

Check whether the subject holds all of the permissions

POST /api/v1/authz/check-all Body: {   \"permissions\": [\"document.edit\", \"document.publish\"],   \"context\": {\"resource_id\": \"doc-123\"},   \"subject\": {\"type\": \"user\", \"id\": \"<uuid>\"}   // optional — see /check }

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$checkPermissionsBulkRequest = new \LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest(); // \LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest

try {
    $result = $apiInstance->checkAllPermissions($checkPermissionsBulkRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->checkAllPermissions: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **checkPermissionsBulkRequest** | [**\LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest**](../Model/CheckPermissionsBulkRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CheckAnyPermissionResponse**](../Model/CheckAnyPermissionResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `checkAnyPermission()`

```php
checkAnyPermission($checkPermissionsBulkRequest): \LumoAuth\ApiClient\Model\CheckAnyPermissionResponse
```

Check whether the subject holds any of the permissions

POST /api/v1/authz/check-any Body: {   \"permissions\": [\"document.edit\", \"document.view\"],   \"context\": {\"resource_id\": \"doc-123\"},   \"subject\": {\"type\": \"user\", \"id\": \"<uuid>\"}   // optional — see /check }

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$checkPermissionsBulkRequest = new \LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest(); // \LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest

try {
    $result = $apiInstance->checkAnyPermission($checkPermissionsBulkRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->checkAnyPermission: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **checkPermissionsBulkRequest** | [**\LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest**](../Model/CheckPermissionsBulkRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CheckAnyPermissionResponse**](../Model/CheckAnyPermissionResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `checkPermission()`

```php
checkPermission($checkPermissionRequest): \LumoAuth\ApiClient\Model\CheckPermissionResponse
```

Check one permission

POST /api/v1/authz/check Body: {   \"permission\": \"document.edit\",   \"context\": {\"resource_id\": \"doc-123\"},        // read: resource_id + defined environment attribute slugs   \"subject\": {\"type\": \"user\", \"id\": \"<uuid>\"}   // optional — defaults to the caller }  All four check endpoints accept the optional `subject`. Naming a subject other than the caller requires the `authz.check` permission or the `authz:check` scope (403 `insufficient_permissions` otherwise) — see ThirdPartySubjectGuard.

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$checkPermissionRequest = new \LumoAuth\ApiClient\Model\CheckPermissionRequest(); // \LumoAuth\ApiClient\Model\CheckPermissionRequest

try {
    $result = $apiInstance->checkPermission($checkPermissionRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->checkPermission: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **checkPermissionRequest** | [**\LumoAuth\ApiClient\Model\CheckPermissionRequest**](../Model/CheckPermissionRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CheckPermissionResponse**](../Model/CheckPermissionResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `checkPermissionsBulk()`

```php
checkPermissionsBulk($checkPermissionsBulkRequest): \LumoAuth\ApiClient\Model\CheckPermissionsBulkResponse
```

Check up to 100 permissions in one call

POST /api/v1/authz/check-bulk Body: {   \"permissions\": [\"document.edit\", \"document.delete\"],   \"context\": {\"resource_id\": \"doc-123\"},   \"subject\": {\"type\": \"user\", \"id\": \"<uuid>\"}   // optional — see /check }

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$checkPermissionsBulkRequest = new \LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest(); // \LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest

try {
    $result = $apiInstance->checkPermissionsBulk($checkPermissionsBulkRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->checkPermissionsBulk: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **checkPermissionsBulkRequest** | [**\LumoAuth\ApiClient\Model\CheckPermissionsBulkRequest**](../Model/CheckPermissionsBulkRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CheckPermissionsBulkResponse**](../Model/CheckPermissionsBulkResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `checkRelation()`

```php
checkRelation($checkRelationRequest): \LumoAuth\ApiClient\Model\CheckRelationResponse
```

Zanzibar relationship check

POST /api/v1/authz/zanzibar/check Body: {   \"object\": \"document:123\",   \"relation\": \"viewer\",   \"subject\": \"user:456\" }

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$checkRelationRequest = new \LumoAuth\ApiClient\Model\CheckRelationRequest(); // \LumoAuth\ApiClient\Model\CheckRelationRequest

try {
    $result = $apiInstance->checkRelation($checkRelationRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->checkRelation: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **checkRelationRequest** | [**\LumoAuth\ApiClient\Model\CheckRelationRequest**](../Model/CheckRelationRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CheckRelationResponse**](../Model/CheckRelationResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `checkRelationScoped()`

```php
checkRelationScoped($orgId, $checkRelationScopedRequest): \LumoAuth\ApiClient\Model\CheckRelationScopedResponse
```

Zanzibar relationship check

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$checkRelationScopedRequest = new \LumoAuth\ApiClient\Model\CheckRelationScopedRequest(); // \LumoAuth\ApiClient\Model\CheckRelationScopedRequest

try {
    $result = $apiInstance->checkRelationScoped($orgId, $checkRelationScopedRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->checkRelationScoped: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **checkRelationScopedRequest** | [**\LumoAuth\ApiClient\Model\CheckRelationScopedRequest**](../Model/CheckRelationScopedRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\CheckRelationScopedResponse**](../Model/CheckRelationScopedResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `evaluate()`

```php
evaluate($evaluateRequest): \LumoAuth\ApiClient\Model\AuthZenDecision
```

AuthZEN 1.0 access evaluation

POST /api/v1/authz/v1/evaluation Body: {   \"subject\":  {\"type\": \"user\"|\"agent\", \"id\": \"...\"},   \"action\":   {\"name\": \"...\"},   \"resource\": {\"type\": \"...\", \"id\": \"...\"},   \"context\":  {...} } Response: {\"decision\": true|false, \"context\": {...}?}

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$evaluateRequest = new \LumoAuth\ApiClient\Model\EvaluateRequest(); // \LumoAuth\ApiClient\Model\EvaluateRequest | AuthZEN Authorization API 1.0 evaluation request.

try {
    $result = $apiInstance->evaluate($evaluateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->evaluate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **evaluateRequest** | [**\LumoAuth\ApiClient\Model\EvaluateRequest**](../Model/EvaluateRequest.md)| AuthZEN Authorization API 1.0 evaluation request. | |

### Return type

[**\LumoAuth\ApiClient\Model\AuthZenDecision**](../Model/AuthZenDecision.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `evaluateBatch()`

```php
evaluateBatch($evaluateBatchRequest): \LumoAuth\ApiClient\Model\EvaluateBatchResponse
```

AuthZEN 1.0 boxcarred access evaluations

POST /api/v1/authz/v1/evaluations Body: {   \"subject\":  {...}?,   // optional defaults, overridden per item   \"action\":   {...}?,   \"resource\": {...}?,   \"context\":  {...}?,   \"evaluations\": [{...}, ...] } Response: {\"evaluations\": [{\"decision\": ...}, ...]} preserving order.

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$evaluateBatchRequest = new \LumoAuth\ApiClient\Model\EvaluateBatchRequest(); // \LumoAuth\ApiClient\Model\EvaluateBatchRequest | AuthZEN Authorization API 1.0 batch evaluation request.

try {
    $result = $apiInstance->evaluateBatch($evaluateBatchRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->evaluateBatch: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **evaluateBatchRequest** | [**\LumoAuth\ApiClient\Model\EvaluateBatchRequest**](../Model/EvaluateBatchRequest.md)| AuthZEN Authorization API 1.0 batch evaluation request. | |

### Return type

[**\LumoAuth\ApiClient\Model\EvaluateBatchResponse**](../Model/EvaluateBatchResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `expandRelation()`

```php
expandRelation($expandRelationRequest): \LumoAuth\ApiClient\Model\ExpandRelationResponse
```

Zanzibar-style userset expansion: every subject that satisfies `object#relation`, as a tree that mirrors the namespace rewrites.

POST /api/v1/authz/zanzibar/expand Body: {   \"object\": \"document:123\",   \"relation\": \"viewer\" } Response: {   \"tree\": {     \"type\": \"union\" | \"intersection\" | \"leaf\",     \"object\": \"document:123\",     \"relation\": \"viewer\",     \"children\": [ ...nested nodes... ],     \"subjects\": [ \"user:1\", \"group:2#member\" ]   } }  Expansion always reveals other subjects, so it requires the oracle privilege (`authz.check` permission or `authz:check` scope) — there is no \"self\" variant.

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$expandRelationRequest = new \LumoAuth\ApiClient\Model\ExpandRelationRequest(); // \LumoAuth\ApiClient\Model\ExpandRelationRequest

try {
    $result = $apiInstance->expandRelation($expandRelationRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->expandRelation: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **expandRelationRequest** | [**\LumoAuth\ApiClient\Model\ExpandRelationRequest**](../Model/ExpandRelationRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ExpandRelationResponse**](../Model/ExpandRelationResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `expandRelationScoped()`

```php
expandRelationScoped($orgId, $expandRelationRequest): \LumoAuth\ApiClient\Model\ExpandRelationResponse
```

Zanzibar Expand: the userset tree of every subject satisfying `object#relation`. Always reveals other subjects, so it requires the oracle privilege (`authz.check` permission or `authz:check` scope).

Body: {\"object\": \"document:123\", \"relation\": \"viewer\"} Response: {\"tree\": {\"type\", \"object\", \"relation\", \"children\", \"subjects\"}}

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$expandRelationRequest = new \LumoAuth\ApiClient\Model\ExpandRelationRequest(); // \LumoAuth\ApiClient\Model\ExpandRelationRequest

try {
    $result = $apiInstance->expandRelationScoped($orgId, $expandRelationRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->expandRelationScoped: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **expandRelationRequest** | [**\LumoAuth\ApiClient\Model\ExpandRelationRequest**](../Model/ExpandRelationRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\ExpandRelationResponse**](../Model/ExpandRelationResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getMyAttributes()`

```php
getMyAttributes($orgId): \LumoAuth\ApiClient\Model\GetMyAttributesResponse
```

The caller's ABAC subject attributes

GET /api/v1/abac/my-attributes

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->getMyAttributes($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->getMyAttributes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetMyAttributesResponse**](../Model/GetMyAttributesResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getResourceAttributes()`

```php
getResourceAttributes($orgId, $resourceType, $resourceId): \LumoAuth\ApiClient\Model\GetResourceAttributesResponse
```

Attributes stored for a resource

GET /api/v1/abac/resources/{resourceType}/{resourceId}/attributes

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$resourceType = 'resourceType_example'; // string
$resourceId = 'resourceId_example'; // string

try {
    $result = $apiInstance->getResourceAttributes($orgId, $resourceType, $resourceId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->getResourceAttributes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **resourceType** | **string**|  | |
| **resourceId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetResourceAttributesResponse**](../Model/GetResourceAttributesResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `listAttributeDefinitions()`

```php
listAttributeDefinitions($orgId, $type): \LumoAuth\ApiClient\Model\ListAttributeDefinitionsResponse
```

Attribute definitions available to the organization

GET /api/v1/abac/attribute-definitions Query params: type (user|resource|environment)

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$type = 'type_example'; // string

try {
    $result = $apiInstance->listAttributeDefinitions($orgId, $type);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->listAttributeDefinitions: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **type** | **string**|  | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\ListAttributeDefinitionsResponse**](../Model/ListAttributeDefinitionsResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `listPermissions()`

```php
listPermissions(): \LumoAuth\ApiClient\Model\ListPermissionsResponse
```

List the caller's effective permissions

GET /api/v1/authz/permissions  Inventory endpoint: a bearer access token needs the `authz:read` scope (the check endpoints stay open to any authenticated token).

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


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);

try {
    $result = $apiInstance->listPermissions();
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->listPermissions: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**\LumoAuth\ApiClient\Model\ListPermissionsResponse**](../Model/ListPermissionsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `setResourceAttribute()`

```php
setResourceAttribute($orgId, $resourceType, $resourceId, $attributeSlug, $setResourceAttributeRequest): \LumoAuth\ApiClient\Model\SetResourceAttributeResponse
```

Set a resource attribute

PUT /api/v1/abac/resources/{resourceType}/{resourceId}/attributes/{attributeSlug} Body: { value: any }

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$resourceType = 'resourceType_example'; // string
$resourceId = 'resourceId_example'; // string
$attributeSlug = 'attributeSlug_example'; // string
$setResourceAttributeRequest = new \LumoAuth\ApiClient\Model\SetResourceAttributeRequest(); // \LumoAuth\ApiClient\Model\SetResourceAttributeRequest

try {
    $result = $apiInstance->setResourceAttribute($orgId, $resourceType, $resourceId, $attributeSlug, $setResourceAttributeRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->setResourceAttribute: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **resourceType** | **string**|  | |
| **resourceId** | **string**|  | |
| **attributeSlug** | **string**|  | |
| **setResourceAttributeRequest** | [**\LumoAuth\ApiClient\Model\SetResourceAttributeRequest**](../Model/SetResourceAttributeRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\SetResourceAttributeResponse**](../Model/SetResourceAttributeResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `setUserAttribute()`

```php
setUserAttribute($orgId, $userId, $attributeSlug, $setResourceAttributeRequest): \LumoAuth\ApiClient\Model\SetUserAttributeResponse
```

Set a user attribute

PUT /api/v1/abac/users/{userId}/attributes/{attributeSlug} Body: { value: any }

### Example

```php
<?php
require_once(__DIR__ . '/vendor/autoload.php');


// Configure Bearer (JWT) authorization: BearerAuth
$config = LumoAuth\ApiClient\Configuration::getDefaultConfiguration()->setAccessToken('YOUR_ACCESS_TOKEN');


$apiInstance = new LumoAuth\ApiClient\Api\AuthorizationApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$userId = 'userId_example'; // string
$attributeSlug = 'attributeSlug_example'; // string
$setResourceAttributeRequest = new \LumoAuth\ApiClient\Model\SetResourceAttributeRequest(); // \LumoAuth\ApiClient\Model\SetResourceAttributeRequest

try {
    $result = $apiInstance->setUserAttribute($orgId, $userId, $attributeSlug, $setResourceAttributeRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AuthorizationApi->setUserAttribute: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **userId** | **string**|  | |
| **attributeSlug** | **string**|  | |
| **setResourceAttributeRequest** | [**\LumoAuth\ApiClient\Model\SetResourceAttributeRequest**](../Model/SetResourceAttributeRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\SetUserAttributeResponse**](../Model/SetUserAttributeResponse.md)

### Authorization

[BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
