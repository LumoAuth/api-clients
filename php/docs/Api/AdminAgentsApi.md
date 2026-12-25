# LumoAuth\ApiClient\AdminAgentsApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminAgentLimitsCreate()**](AdminAgentsApi.md#adminAgentLimitsCreate) | **POST** /orgs/{orgId}/api/v1/admin/agent-limits | Create a limit rule |
| [**adminAgentLimitsDelete()**](AdminAgentsApi.md#adminAgentLimitsDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Delete a limit rule |
| [**adminAgentLimitsGet()**](AdminAgentsApi.md#adminAgentLimitsGet) | **GET** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Get a limit rule |
| [**adminAgentLimitsList()**](AdminAgentsApi.md#adminAgentLimitsList) | **GET** /orgs/{orgId}/api/v1/admin/agent-limits | List limit rules |
| [**adminAgentLimitsUpdate()**](AdminAgentsApi.md#adminAgentLimitsUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Change a limit rule |
| [**adminAgentsActivate()**](AdminAgentsApi.md#adminAgentsActivate) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/activate | Activate an agent |
| [**adminAgentsAgentsDisable()**](AdminAgentsApi.md#adminAgentsAgentsDisable) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/disable | Disable agent |
| [**adminAgentsAgentsEnable()**](AdminAgentsApi.md#adminAgentsAgentsEnable) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/enable | Enable agent |
| [**adminAgentsAgentsRotateKey()**](AdminAgentsApi.md#adminAgentsAgentsRotateKey) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/rotate-key | Rotate agent API key |
| [**adminAgentsCreate()**](AdminAgentsApi.md#adminAgentsCreate) | **POST** /orgs/{orgId}/api/v1/admin/agents | Create a new agent |
| [**adminAgentsDeactivate()**](AdminAgentsApi.md#adminAgentsDeactivate) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/deactivate | Deactivate an agent |
| [**adminAgentsDelete()**](AdminAgentsApi.md#adminAgentsDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Delete an agent |
| [**adminAgentsGenerateToken()**](AdminAgentsApi.md#adminAgentsGenerateToken) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/token | Generate a token for the agent |
| [**adminAgentsGet()**](AdminAgentsApi.md#adminAgentsGet) | **GET** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Get a single agent by ID or agentId |
| [**adminAgentsGetScopes()**](AdminAgentsApi.md#adminAgentsGetScopes) | **GET** /orgs/{orgId}/api/v1/admin/agents/{agentId}/scopes | Get agent scopes/capabilities |
| [**adminAgentsList()**](AdminAgentsApi.md#adminAgentsList) | **GET** /orgs/{orgId}/api/v1/admin/agents | List all agents in the tenant |
| [**adminAgentsReportUsage()**](AdminAgentsApi.md#adminAgentsReportUsage) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/usage | Report model tokens and cost for an agent |
| [**adminAgentsRevokeKey()**](AdminAgentsApi.md#adminAgentsRevokeKey) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/revoke-key | Revoke agent API key (nullify it so it can no longer authenticate) |
| [**adminAgentsRotateCredentials()**](AdminAgentsApi.md#adminAgentsRotateCredentials) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/rotate-credentials | Rotate agent credentials |
| [**adminAgentsSetScopes()**](AdminAgentsApi.md#adminAgentsSetScopes) | **PUT** /orgs/{orgId}/api/v1/admin/agents/{agentId}/scopes | Update agent scopes/capabilities |
| [**patchAdminAgentsUpdate()**](AdminAgentsApi.md#patchAdminAgentsUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Update an existing agent |
| [**putAdminAgentsUpdate()**](AdminAgentsApi.md#putAdminAgentsUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Update an existing agent |


## `adminAgentLimitsCreate()`

```php
adminAgentLimitsCreate($orgId, $adminAgentLimitsCreateRequest): \LumoAuth\ApiClient\Model\AdminAgentLimitsCreateResponse
```

Create a limit rule

Creates a rule that limits how often an agent may do an action, how much the amounts may sum up to, or both. The rule applies from the next decision on. Your plan sets how many rules an organization may have.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminAgentLimitsCreateRequest = new \LumoAuth\ApiClient\Model\AdminAgentLimitsCreateRequest(); // \LumoAuth\ApiClient\Model\AdminAgentLimitsCreateRequest

try {
    $result = $apiInstance->adminAgentLimitsCreate($orgId, $adminAgentLimitsCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentLimitsCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminAgentLimitsCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentLimitsCreateRequest**](../Model/AdminAgentLimitsCreateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentLimitsCreateResponse**](../Model/AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentLimitsDelete()`

```php
adminAgentLimitsDelete($orgId, $limitId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete a limit rule

Deletes the rule and its counters. The action is no longer limited by it from the next decision on.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$limitId = 'limitId_example'; // string

try {
    $result = $apiInstance->adminAgentLimitsDelete($orgId, $limitId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentLimitsDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **limitId** | **string**|  | |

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

## `adminAgentLimitsGet()`

```php
adminAgentLimitsGet($orgId, $limitId): \LumoAuth\ApiClient\Model\AdminAgentLimitsCreateResponse
```

Get a limit rule

One rule, with what it has counted in the window that is running now.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$limitId = 'limitId_example'; // string

try {
    $result = $apiInstance->adminAgentLimitsGet($orgId, $limitId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentLimitsGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **limitId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentLimitsCreateResponse**](../Model/AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentLimitsList()`

```php
adminAgentLimitsList($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentLimitsListResponse
```

List limit rules

Every limit rule of the organization, oldest first, each with what it has counted in the window that is running now. With agent_id, only the rules written for that agent (rules for every agent are not included).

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string | Only the rules written for this agent.

try {
    $result = $apiInstance->adminAgentLimitsList($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentLimitsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**| Only the rules written for this agent. | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentLimitsListResponse**](../Model/AdminAgentLimitsListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentLimitsUpdate()`

```php
adminAgentLimitsUpdate($orgId, $limitId, $adminAgentLimitsUpdateRequest): \LumoAuth\ApiClient\Model\AdminAgentLimitsCreateResponse
```

Change a limit rule

Changes the fields that you send; the others keep their value. A change of action, scope, window, currency or agent starts the count of the rule again, because the earlier count was for another rule. Send \"max_amount\": null or \"max_count\": null to remove one ceiling; a rule keeps at least one.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$limitId = 'limitId_example'; // string
$adminAgentLimitsUpdateRequest = new \LumoAuth\ApiClient\Model\AdminAgentLimitsUpdateRequest(); // \LumoAuth\ApiClient\Model\AdminAgentLimitsUpdateRequest

try {
    $result = $apiInstance->adminAgentLimitsUpdate($orgId, $limitId, $adminAgentLimitsUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentLimitsUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **limitId** | **string**|  | |
| **adminAgentLimitsUpdateRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentLimitsUpdateRequest**](../Model/AdminAgentLimitsUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentLimitsCreateResponse**](../Model/AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsActivate()`

```php
adminAgentsActivate($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentsActivateResponse
```

Activate an agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminAgentsActivate($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsActivate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsActivateResponse**](../Model/AdminAgentsActivateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsAgentsDisable()`

```php
adminAgentsAgentsDisable($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentsAgentsDisableResponse
```

Disable agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminAgentsAgentsDisable($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsAgentsDisable: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsAgentsDisableResponse**](../Model/AdminAgentsAgentsDisableResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsAgentsEnable()`

```php
adminAgentsAgentsEnable($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentsAgentsEnableResponse
```

Enable agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminAgentsAgentsEnable($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsAgentsEnable: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsAgentsEnableResponse**](../Model/AdminAgentsAgentsEnableResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsAgentsRotateKey()`

```php
adminAgentsAgentsRotateKey($orgId, $agentId, $adminAgentsAgentsRotateKeyRequest): \LumoAuth\ApiClient\Model\AdminAgentsAgentsRotateKeyResponse
```

Rotate agent API key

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$adminAgentsAgentsRotateKeyRequest = new \LumoAuth\ApiClient\Model\AdminAgentsAgentsRotateKeyRequest(); // \LumoAuth\ApiClient\Model\AdminAgentsAgentsRotateKeyRequest | Optional lifetime of the new API key. Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days).

try {
    $result = $apiInstance->adminAgentsAgentsRotateKey($orgId, $agentId, $adminAgentsAgentsRotateKeyRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsAgentsRotateKey: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |
| **adminAgentsAgentsRotateKeyRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentsAgentsRotateKeyRequest**](../Model/AdminAgentsAgentsRotateKeyRequest.md)| Optional lifetime of the new API key. Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsAgentsRotateKeyResponse**](../Model/AdminAgentsAgentsRotateKeyResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsCreate()`

```php
adminAgentsCreate($orgId, $adminAgentsCreateRequest): \LumoAuth\ApiClient\Model\AdminAgentsCreateResponse
```

Create a new agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminAgentsCreateRequest = new \LumoAuth\ApiClient\Model\AdminAgentsCreateRequest(); // \LumoAuth\ApiClient\Model\AdminAgentsCreateRequest

try {
    $result = $apiInstance->adminAgentsCreate($orgId, $adminAgentsCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminAgentsCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentsCreateRequest**](../Model/AdminAgentsCreateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsCreateResponse**](../Model/AdminAgentsCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsDeactivate()`

```php
adminAgentsDeactivate($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentsDeactivateResponse
```

Deactivate an agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminAgentsDeactivate($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsDeactivate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsDeactivateResponse**](../Model/AdminAgentsDeactivateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsDelete()`

```php
adminAgentsDelete($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentsDeleteResponse
```

Delete an agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminAgentsDelete($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsDeleteResponse**](../Model/AdminAgentsDeleteResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsGenerateToken()`

```php
adminAgentsGenerateToken($orgId, $agentId, $adminAgentsGenerateTokenRequest): \LumoAuth\ApiClient\Model\AdminAgentsGenerateTokenResponse
```

Generate a token for the agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$adminAgentsGenerateTokenRequest = new \LumoAuth\ApiClient\Model\AdminAgentsGenerateTokenRequest(); // \LumoAuth\ApiClient\Model\AdminAgentsGenerateTokenRequest

try {
    $result = $apiInstance->adminAgentsGenerateToken($orgId, $agentId, $adminAgentsGenerateTokenRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsGenerateToken: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |
| **adminAgentsGenerateTokenRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentsGenerateTokenRequest**](../Model/AdminAgentsGenerateTokenRequest.md)|  | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsGenerateTokenResponse**](../Model/AdminAgentsGenerateTokenResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsGet()`

```php
adminAgentsGet($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentsGetResponse
```

Get a single agent by ID or agentId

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminAgentsGet($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsGetResponse**](../Model/AdminAgentsGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsGetScopes()`

```php
adminAgentsGetScopes($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentsGetScopesResponse
```

Get agent scopes/capabilities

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminAgentsGetScopes($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsGetScopes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsGetScopesResponse**](../Model/AdminAgentsGetScopesResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsList()`

```php
adminAgentsList($orgId, $sortBy, $sortDir): \LumoAuth\ApiClient\Model\AdminAgentsListResponse
```

List all agents in the tenant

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$sortBy = 'sortBy_example'; // string | Sort field. Default: name. Another value is ignored.
$sortDir = 'ASC'; // string | Sort direction, used with sortBy.

try {
    $result = $apiInstance->adminAgentsList($orgId, $sortBy, $sortDir);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **sortBy** | **string**| Sort field. Default: name. Another value is ignored. | [optional] |
| **sortDir** | **string**| Sort direction, used with sortBy. | [optional] [default to &#39;ASC&#39;] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsListResponse**](../Model/AdminAgentsListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsReportUsage()`

```php
adminAgentsReportUsage($orgId, $agentId, $adminAgentsReportUsageRequest): \LumoAuth\ApiClient\Model\AdminAgentsReportUsageResponse
```

Report model tokens and cost for an agent

For a trusted component of your organization, such as an AI gateway's spend callback or an orchestrator, that sees the agent's model calls. Adds the tokens and cost to the agent's budget windows (current UTC hour, day and month), exactly like POST /agents/me/usage from the agent itself. The report adds no API call and is accepted even when the budget is spent.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$adminAgentsReportUsageRequest = new \LumoAuth\ApiClient\Model\AdminAgentsReportUsageRequest(); // \LumoAuth\ApiClient\Model\AdminAgentsReportUsageRequest

try {
    $result = $apiInstance->adminAgentsReportUsage($orgId, $agentId, $adminAgentsReportUsageRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsReportUsage: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |
| **adminAgentsReportUsageRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentsReportUsageRequest**](../Model/AdminAgentsReportUsageRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsReportUsageResponse**](../Model/AdminAgentsReportUsageResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsRevokeKey()`

```php
adminAgentsRevokeKey($orgId, $agentId): \LumoAuth\ApiClient\Model\AdminAgentsRevokeKeyResponse
```

Revoke agent API key (nullify it so it can no longer authenticate)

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminAgentsRevokeKey($orgId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsRevokeKey: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsRevokeKeyResponse**](../Model/AdminAgentsRevokeKeyResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsRotateCredentials()`

```php
adminAgentsRotateCredentials($orgId, $agentId, $adminAgentsAgentsRotateKeyRequest): \LumoAuth\ApiClient\Model\AdminAgentsRotateCredentialsResponse
```

Rotate agent credentials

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$adminAgentsAgentsRotateKeyRequest = new \LumoAuth\ApiClient\Model\AdminAgentsAgentsRotateKeyRequest(); // \LumoAuth\ApiClient\Model\AdminAgentsAgentsRotateKeyRequest | For an api_key agent, the optional lifetime of the new key (ignored for a client secret). Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days).

try {
    $result = $apiInstance->adminAgentsRotateCredentials($orgId, $agentId, $adminAgentsAgentsRotateKeyRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsRotateCredentials: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |
| **adminAgentsAgentsRotateKeyRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentsAgentsRotateKeyRequest**](../Model/AdminAgentsAgentsRotateKeyRequest.md)| For an api_key agent, the optional lifetime of the new key (ignored for a client secret). Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsRotateCredentialsResponse**](../Model/AdminAgentsRotateCredentialsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminAgentsSetScopes()`

```php
adminAgentsSetScopes($orgId, $agentId, $adminAgentsSetScopesRequest): \LumoAuth\ApiClient\Model\AdminAgentsSetScopesResponse
```

Update agent scopes/capabilities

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$adminAgentsSetScopesRequest = new \LumoAuth\ApiClient\Model\AdminAgentsSetScopesRequest(); // \LumoAuth\ApiClient\Model\AdminAgentsSetScopesRequest

try {
    $result = $apiInstance->adminAgentsSetScopes($orgId, $agentId, $adminAgentsSetScopesRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->adminAgentsSetScopes: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |
| **adminAgentsSetScopesRequest** | [**\LumoAuth\ApiClient\Model\AdminAgentsSetScopesRequest**](../Model/AdminAgentsSetScopesRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminAgentsSetScopesResponse**](../Model/AdminAgentsSetScopesResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `patchAdminAgentsUpdate()`

```php
patchAdminAgentsUpdate($orgId, $agentId, $putAdminAgentsUpdateRequest): \LumoAuth\ApiClient\Model\PutAdminAgentsUpdateResponse
```

Update an existing agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$putAdminAgentsUpdateRequest = new \LumoAuth\ApiClient\Model\PutAdminAgentsUpdateRequest(); // \LumoAuth\ApiClient\Model\PutAdminAgentsUpdateRequest

try {
    $result = $apiInstance->patchAdminAgentsUpdate($orgId, $agentId, $putAdminAgentsUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->patchAdminAgentsUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |
| **putAdminAgentsUpdateRequest** | [**\LumoAuth\ApiClient\Model\PutAdminAgentsUpdateRequest**](../Model/PutAdminAgentsUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\PutAdminAgentsUpdateResponse**](../Model/PutAdminAgentsUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `putAdminAgentsUpdate()`

```php
putAdminAgentsUpdate($orgId, $agentId, $putAdminAgentsUpdateRequest): \LumoAuth\ApiClient\Model\PutAdminAgentsUpdateResponse
```

Update an existing agent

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminAgentsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$putAdminAgentsUpdateRequest = new \LumoAuth\ApiClient\Model\PutAdminAgentsUpdateRequest(); // \LumoAuth\ApiClient\Model\PutAdminAgentsUpdateRequest

try {
    $result = $apiInstance->putAdminAgentsUpdate($orgId, $agentId, $putAdminAgentsUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminAgentsApi->putAdminAgentsUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | |
| **putAdminAgentsUpdateRequest** | [**\LumoAuth\ApiClient\Model\PutAdminAgentsUpdateRequest**](../Model/PutAdminAgentsUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\PutAdminAgentsUpdateResponse**](../Model/PutAdminAgentsUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
