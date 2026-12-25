# LumoAuth\ApiClient\AdminLumoTetherApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminTetherDevicesApprove()**](AdminLumoTetherApi.md#adminTetherDevicesApprove) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device |
| [**adminTetherDevicesGet()**](AdminLumoTetherApi.md#adminTetherDevicesGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device |
| [**adminTetherDevicesInventory()**](AdminLumoTetherApi.md#adminTetherDevicesInventory) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device |
| [**adminTetherDevicesInventoryChanges()**](AdminLumoTetherApi.md#adminTetherDevicesInventoryChanges) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device |
| [**adminTetherDevicesList()**](AdminLumoTetherApi.md#adminTetherDevicesList) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices |
| [**adminTetherDevicesRevoke()**](AdminLumoTetherApi.md#adminTetherDevicesRevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device |
| [**adminTetherEventsList()**](AdminLumoTetherApi.md#adminTetherEventsList) | **GET** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events |
| [**adminTetherEventsListContent()**](AdminLumoTetherApi.md#adminTetherEventsListContent) | **GET** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content |
| [**adminTetherPolicyGet()**](AdminLumoTetherApi.md#adminTetherPolicyGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy |
| [**adminTetherPolicyUpdate()**](AdminLumoTetherApi.md#adminTetherPolicyUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy |
| [**adminTetherRulesGet()**](AdminLumoTetherApi.md#adminTetherRulesGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules |
| [**adminTetherRulesReplace()**](AdminLumoTetherApi.md#adminTetherRulesReplace) | **PUT** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules |
| [**adminTetherSessionsEvents()**](AdminLumoTetherApi.md#adminTetherSessionsEvents) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session |
| [**adminTetherSessionsEventsContent()**](AdminLumoTetherApi.md#adminTetherSessionsEventsContent) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content |
| [**adminTetherSessionsGet()**](AdminLumoTetherApi.md#adminTetherSessionsGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session |
| [**adminTetherSessionsList()**](AdminLumoTetherApi.md#adminTetherSessionsList) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions |
| [**adminTetherSettingsGet()**](AdminLumoTetherApi.md#adminTetherSettingsGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings |
| [**adminTetherSettingsUpdate()**](AdminLumoTetherApi.md#adminTetherSettingsUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings |
| [**adminTetherTokensCreate()**](AdminLumoTetherApi.md#adminTetherTokensCreate) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token |
| [**adminTetherTokensDelete()**](AdminLumoTetherApi.md#adminTetherTokensDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token |
| [**adminTetherTokensList()**](AdminLumoTetherApi.md#adminTetherTokensList) | **GET** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens |
| [**adminTetherTokensRevoke()**](AdminLumoTetherApi.md#adminTetherTokensRevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token |


## `adminTetherDevicesApprove()`

```php
adminTetherDevicesApprove($orgId, $deviceId): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Approve a Lumo Tether device

Accepts a device that waits for approval. It sends its records at its next sync.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$deviceId = 'deviceId_example'; // string

try {
    $result = $apiInstance->adminTetherDevicesApprove($orgId, $deviceId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherDevicesApprove: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **deviceId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherDevicesGet()`

```php
adminTetherDevicesGet($orgId, $deviceId): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Get a Lumo Tether device

One computer: its state, the people on it, and the coding tools that are used there.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$deviceId = 'deviceId_example'; // string

try {
    $result = $apiInstance->adminTetherDevicesGet($orgId, $deviceId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherDevicesGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **deviceId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherDevicesInventory()`

```php
adminTetherDevicesInventory($orgId, $deviceId, $page, $limit): \LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse
```

List the inventory files of a Lumo Tether device

The instruction, rules, settings, hook, permission and MCP files that the device reported, system-level files first, then by OS account and path. The inventory holds paths, hashes and facts. It never holds the content of a file or the value of a secret: `secret_vars` are the names of the variables, headers or options that hold one. A path is `sha256:<hex>` when the collection policy hashes paths. Files that the device has not reported within the organization's retention period are not returned.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$deviceId = 'deviceId_example'; // string
$page = 1; // int
$limit = 25; // int

try {
    $result = $apiInstance->adminTetherDevicesInventory($orgId, $deviceId, $page, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherDevicesInventory: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **deviceId** | **string**|  | |
| **page** | **int**|  | [optional] [default to 1] |
| **limit** | **int**|  | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse**](../Model/AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherDevicesInventoryChanges()`

```php
adminTetherDevicesInventoryChanges($orgId, $deviceId, $page, $limit): \LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse
```

List the inventory changes of a Lumo Tether device

What differed between two reports of the device, newest first: a new file, a changed file, a removed file, each with its findings (a new hook, a switch to acting without asking, a changed API address, a new or changed MCP server). The first report of a device and OS account is the starting point and lists no change. `alerting` says that a finding of the change raises an alert. Changes older than the organization's retention period are not returned.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$deviceId = 'deviceId_example'; // string
$page = 1; // int
$limit = 25; // int

try {
    $result = $apiInstance->adminTetherDevicesInventoryChanges($orgId, $deviceId, $page, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherDevicesInventoryChanges: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **deviceId** | **string**|  | |
| **page** | **int**|  | [optional] [default to 1] |
| **limit** | **int**|  | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse**](../Model/AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherDevicesList()`

```php
adminTetherDevicesList($orgId, $status, $search, $page, $limit): \LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse
```

List Lumo Tether devices

The computers that are enrolled in Lumo Tether, newest enrollment first.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$status = 'all'; // string
$search = 'search_example'; // string | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device.
$page = 1; // int
$limit = 25; // int

try {
    $result = $apiInstance->adminTetherDevicesList($orgId, $status, $search, $page, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherDevicesList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **status** | **string**|  | [optional] [default to &#39;all&#39;] |
| **search** | **string**| Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. | [optional] |
| **page** | **int**|  | [optional] [default to 1] |
| **limit** | **int**|  | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse**](../Model/AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherDevicesRevoke()`

```php
adminTetherDevicesRevoke($orgId, $deviceId): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Revoke a Lumo Tether device

Refuses every later request of the device. Another device can then enroll in its place. Its records stay. A device that is already revoked stays as it is.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$deviceId = 'deviceId_example'; // string

try {
    $result = $apiInstance->adminTetherDevicesRevoke($orgId, $deviceId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherDevicesRevoke: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **deviceId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherEventsList()`

```php
adminTetherEventsList($orgId, $person, $computer, $repo, $tool, $kind, $category, $risk, $outcome, $from, $to, $cursor, $limit): \LumoAuth\ApiClient\Model\AdminTetherSessionsEventsResponse
```

List coding agent events

Prompts, commands, file changes and tool calls of every device, newest first, without content. Without `from`, the last 30 days. Times are UTC. Records older than the organization's retention period are never returned.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$person = 'person_example'; // string
$computer = 'computer_example'; // string
$repo = 'repo_example'; // string
$tool = 'tool_example'; // string
$kind = 'kind_example'; // string
$category = 'category_example'; // string
$risk = 'risk_example'; // string
$outcome = 'outcome_example'; // string | `blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`).
$from = new \DateTime('2013-10-20T19:20:30+01:00'); // \DateTime
$to = new \DateTime('2013-10-20T19:20:30+01:00'); // \DateTime
$cursor = 'cursor_example'; // string | `next_cursor` of the previous answer.
$limit = 25; // int

try {
    $result = $apiInstance->adminTetherEventsList($orgId, $person, $computer, $repo, $tool, $kind, $category, $risk, $outcome, $from, $to, $cursor, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherEventsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **person** | **string**|  | [optional] |
| **computer** | **string**|  | [optional] |
| **repo** | **string**|  | [optional] |
| **tool** | **string**|  | [optional] |
| **kind** | **string**|  | [optional] |
| **category** | **string**|  | [optional] |
| **risk** | **string**|  | [optional] |
| **outcome** | **string**| &#x60;blocked&#x60;: a rule stopped the action. &#x60;would_block&#x60; and &#x60;would_ask&#x60;: a rule matched and only recorded the action. &#x60;asked&#x60;: a rule put the action to a person or to the developer (the event carries &#x60;approval&#x60;). | [optional] |
| **from** | **\DateTime**|  | [optional] |
| **to** | **\DateTime**|  | [optional] |
| **cursor** | **string**| &#x60;next_cursor&#x60; of the previous answer. | [optional] |
| **limit** | **int**|  | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherSessionsEventsResponse**](../Model/AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherEventsListContent()`

```php
adminTetherEventsListContent($orgId, $person, $computer, $repo, $tool, $kind, $category, $risk, $outcome, $from, $to, $cursor, $limit): \LumoAuth\ApiClient\Model\AdminTetherSessionsEventsResponse
```

List coding agent events with their content

Like the list of events, with the recorded prompts, commands, inputs and outputs, and with the same filters. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$person = 'person_example'; // string
$computer = 'computer_example'; // string
$repo = 'repo_example'; // string
$tool = 'tool_example'; // string
$kind = 'kind_example'; // string
$category = 'category_example'; // string
$risk = 'risk_example'; // string
$outcome = 'outcome_example'; // string | As on the list of events.
$from = new \DateTime('2013-10-20T19:20:30+01:00'); // \DateTime
$to = new \DateTime('2013-10-20T19:20:30+01:00'); // \DateTime
$cursor = 'cursor_example'; // string
$limit = 25; // int

try {
    $result = $apiInstance->adminTetherEventsListContent($orgId, $person, $computer, $repo, $tool, $kind, $category, $risk, $outcome, $from, $to, $cursor, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherEventsListContent: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **person** | **string**|  | [optional] |
| **computer** | **string**|  | [optional] |
| **repo** | **string**|  | [optional] |
| **tool** | **string**|  | [optional] |
| **kind** | **string**|  | [optional] |
| **category** | **string**|  | [optional] |
| **risk** | **string**|  | [optional] |
| **outcome** | **string**| As on the list of events. | [optional] |
| **from** | **\DateTime**|  | [optional] |
| **to** | **\DateTime**|  | [optional] |
| **cursor** | **string**|  | [optional] |
| **limit** | **int**|  | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherSessionsEventsResponse**](../Model/AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherPolicyGet()`

```php
adminTetherPolicyGet($orgId): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Get the Lumo Tether collection policy

What Lumo Tether records on developers' computers. The rules have their own endpoint; both share one version number.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminTetherPolicyGet($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherPolicyGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherPolicyUpdate()`

```php
adminTetherPolicyUpdate($orgId, $adminTetherPolicyUpdateRequest): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Update the Lumo Tether collection policy

Send the settings that change; a setting that is not sent keeps its value. Devices apply the new version at their next sync. Tell your developers before you record what they type: in some countries the law or a works council requires it.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminTetherPolicyUpdateRequest = new \LumoAuth\ApiClient\Model\AdminTetherPolicyUpdateRequest(); // \LumoAuth\ApiClient\Model\AdminTetherPolicyUpdateRequest

try {
    $result = $apiInstance->adminTetherPolicyUpdate($orgId, $adminTetherPolicyUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherPolicyUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminTetherPolicyUpdateRequest** | [**\LumoAuth\ApiClient\Model\AdminTetherPolicyUpdateRequest**](../Model/AdminTetherPolicyUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherRulesGet()`

```php
adminTetherRulesGet($orgId): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Get the Lumo Tether rules

The rules that devices apply before a coding agent runs a tool, in order: the first enabled rule that matches decides.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminTetherRulesGet($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherRulesGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherRulesReplace()`

```php
adminTetherRulesReplace($orgId, $adminTetherRulesReplaceRequest): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Replace the Lumo Tether rules

Replaces the whole list of rules. A rule that is not in `list` is deleted. Keep the `id` of a rule to keep its history; a rule without one gets a new ID. A rule that keeps its `id` and its `effect` also keeps `severity`, `mode`, `monitor_until` and `approver` when they are not sent. The settings of the rule set (`fail`, `message`, `mode`, `monitor_until`, `ask_seconds`) keep their stored value when they are not sent. Devices apply the new version at their next sync. Whether a Deny rule blocks an action also depends on the plan and the device seats: see `mode` in the settings.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminTetherRulesReplaceRequest = new \LumoAuth\ApiClient\Model\AdminTetherRulesReplaceRequest(); // \LumoAuth\ApiClient\Model\AdminTetherRulesReplaceRequest

try {
    $result = $apiInstance->adminTetherRulesReplace($orgId, $adminTetherRulesReplaceRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherRulesReplace: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminTetherRulesReplaceRequest** | [**\LumoAuth\ApiClient\Model\AdminTetherRulesReplaceRequest**](../Model/AdminTetherRulesReplaceRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherSessionsEvents()`

```php
adminTetherSessionsEvents($orgId, $id, $cursor): \LumoAuth\ApiClient\Model\AdminTetherSessionsEventsResponse
```

List the events of a session

What happened in a session, oldest first, 100 events at a time, without content. `has_content` says that content was recorded.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$id = 'id_example'; // string
$cursor = 'cursor_example'; // string | `next_cursor` of the previous answer.

try {
    $result = $apiInstance->adminTetherSessionsEvents($orgId, $id, $cursor);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherSessionsEvents: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **id** | **string**|  | |
| **cursor** | **string**| &#x60;next_cursor&#x60; of the previous answer. | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherSessionsEventsResponse**](../Model/AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherSessionsEventsContent()`

```php
adminTetherSessionsEventsContent($orgId, $id, $cursor): \LumoAuth\ApiClient\Model\AdminTetherSessionsEventsResponse
```

List the events of a session with their content

Like the events of a session, with the recorded prompts, commands, inputs and outputs. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$id = 'id_example'; // string
$cursor = 'cursor_example'; // string | `next_cursor` of the previous answer.

try {
    $result = $apiInstance->adminTetherSessionsEventsContent($orgId, $id, $cursor);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherSessionsEventsContent: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **id** | **string**|  | |
| **cursor** | **string**| &#x60;next_cursor&#x60; of the previous answer. | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherSessionsEventsResponse**](../Model/AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherSessionsGet()`

```php
adminTetherSessionsGet($orgId, $id): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Get a coding agent session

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$id = 'id_example'; // string

try {
    $result = $apiInstance->adminTetherSessionsGet($orgId, $id);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherSessionsGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **id** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherSessionsList()`

```php
adminTetherSessionsList($orgId, $person, $computer, $repo, $tool, $from, $to, $page, $limit): \LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse
```

List coding agent sessions

The sessions of coding agents, latest activity first. Times are UTC. Records older than the organization's retention period are never returned.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$person = 'person_example'; // string | Part of a name, an email address or an OS account.
$computer = 'computer_example'; // string | Part of a host name, or a device ID.
$repo = github.com/acme/app; // string
$tool = 'tool_example'; // string
$from = new \DateTime('2013-10-20T19:20:30+01:00'); // \DateTime | First day.
$to = new \DateTime('2013-10-20T19:20:30+01:00'); // \DateTime | Last day, included.
$page = 1; // int
$limit = 25; // int

try {
    $result = $apiInstance->adminTetherSessionsList($orgId, $person, $computer, $repo, $tool, $from, $to, $page, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherSessionsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **person** | **string**| Part of a name, an email address or an OS account. | [optional] |
| **computer** | **string**| Part of a host name, or a device ID. | [optional] |
| **repo** | **string**|  | [optional] |
| **tool** | **string**|  | [optional] |
| **from** | **\DateTime**| First day. | [optional] |
| **to** | **\DateTime**| Last day, included. | [optional] |
| **page** | **int**|  | [optional] [default to 1] |
| **limit** | **int**|  | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse**](../Model/AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherSettingsGet()`

```php
adminTetherSettingsGet($orgId): \LumoAuth\ApiClient\Model\AdminTetherSettingsGetResponse
```

Get the Lumo Tether settings

Whether a new device waits for approval, how long records are kept, whether rules deny or only record now, and how many devices may enroll. The mode and the device numbers follow the plan and the device seats; they are read-only here.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->adminTetherSettingsGet($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherSettingsGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherSettingsGetResponse**](../Model/AdminTetherSettingsGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherSettingsUpdate()`

```php
adminTetherSettingsUpdate($orgId, $adminTetherSettingsUpdateRequest): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Update the Lumo Tether settings

A setting that is not sent keeps its value. A shorter retention period deletes older records the next night; they cannot be restored. Switching approval off does not approve the devices that already wait.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminTetherSettingsUpdateRequest = new \LumoAuth\ApiClient\Model\AdminTetherSettingsUpdateRequest(); // \LumoAuth\ApiClient\Model\AdminTetherSettingsUpdateRequest

try {
    $result = $apiInstance->adminTetherSettingsUpdate($orgId, $adminTetherSettingsUpdateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherSettingsUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminTetherSettingsUpdateRequest** | [**\LumoAuth\ApiClient\Model\AdminTetherSettingsUpdateRequest**](../Model/AdminTetherSettingsUpdateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherTokensCreate()`

```php
adminTetherTokensCreate($orgId, $adminTetherTokensCreateRequest): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Create a Lumo Tether enrollment token

A computer enrolls with the token without anyone signing in. The answer holds the token; it cannot be read again.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminTetherTokensCreateRequest = new \LumoAuth\ApiClient\Model\AdminTetherTokensCreateRequest(); // \LumoAuth\ApiClient\Model\AdminTetherTokensCreateRequest

try {
    $result = $apiInstance->adminTetherTokensCreate($orgId, $adminTetherTokensCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherTokensCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminTetherTokensCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminTetherTokensCreateRequest**](../Model/AdminTetherTokensCreateRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherTokensDelete()`

```php
adminTetherTokensDelete($orgId, $id): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete a Lumo Tether enrollment token

Removes a token that was revoked or has expired from the list. A token that can still enroll computers is refused: revoke it first. Computers that the token enrolled stay enrolled.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$id = 'id_example'; // string

try {
    $result = $apiInstance->adminTetherTokensDelete($orgId, $id);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherTokensDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **id** | **string**|  | |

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

## `adminTetherTokensList()`

```php
adminTetherTokensList($orgId, $page, $limit): \LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse
```

List Lumo Tether enrollment tokens

The enrollment tokens, newest first. The token itself is never returned here, only its first characters.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$page = 1; // int
$limit = 25; // int

try {
    $result = $apiInstance->adminTetherTokensList($orgId, $page, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherTokensList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **page** | **int**|  | [optional] [default to 1] |
| **limit** | **int**|  | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminTetherDevicesListResponse**](../Model/AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminTetherTokensRevoke()`

```php
adminTetherTokensRevoke($orgId, $id): \LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse
```

Revoke a Lumo Tether enrollment token

No more computers can enroll with the token. Computers that it enrolled stay enrolled.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminLumoTetherApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$id = 'id_example'; // string

try {
    $result = $apiInstance->adminTetherTokensRevoke($orgId, $id);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminLumoTetherApi->adminTetherTokensRevoke: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **id** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminPoppyUpdateResponse**](../Model/AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
