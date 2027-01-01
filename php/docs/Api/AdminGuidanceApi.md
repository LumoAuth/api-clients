# LumoAuth\ApiClient\AdminGuidanceApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**getAttentionFinding()**](AdminGuidanceApi.md#getAttentionFinding) | **GET** /orgs/{orgId}/api/v1/admin/attention/findings/{findingId} | Get one finding |
| [**getAttentionSummary()**](AdminGuidanceApi.md#getAttentionSummary) | **GET** /orgs/{orgId}/api/v1/admin/attention/summary | Get the summary of \&quot;Needs attention\&quot; |
| [**getNextSteps()**](AdminGuidanceApi.md#getNextSteps) | **GET** /orgs/{orgId}/api/v1/admin/next-steps | Get the next steps |
| [**listAttentionFindings()**](AdminGuidanceApi.md#listAttentionFindings) | **GET** /orgs/{orgId}/api/v1/admin/attention/findings | List the findings of \&quot;Needs attention\&quot; |
| [**markAttentionFindingExpected()**](AdminGuidanceApi.md#markAttentionFindingExpected) | **POST** /orgs/{orgId}/api/v1/admin/attention/findings/{findingId}/expected | Answer a finding with \&quot;This was expected\&quot; |
| [**resolveAttentionFinding()**](AdminGuidanceApi.md#resolveAttentionFinding) | **POST** /orgs/{orgId}/api/v1/admin/attention/findings/{findingId}/resolve | Answer a finding with \&quot;Mark as handled\&quot; |


## `getAttentionFinding()`

```php
getAttentionFinding($findingId, $orgId): \LumoAuth\ApiClient\Model\GetAttentionFindingResponse
```

Get one finding

One finding with its facts and with the remedies that this caller may use now. Each remedy names the Admin API route that does it (`api`, null when only the portal offers it) and the portal page. A finding of another organization, and one that this caller is not asked about, answers 404.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminGuidanceApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$findingId = 56; // int
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->getAttentionFinding($findingId, $orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGuidanceApi->getAttentionFinding: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **findingId** | **int**|  | |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetAttentionFindingResponse**](../Model/GetAttentionFindingResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getAttentionSummary()`

```php
getAttentionSummary($orgId): \LumoAuth\ApiClient\Model\GetAttentionSummaryResponse
```

Get the summary of \"Needs attention\"

The security score with the changes that would raise it, the number of weeks in a row without an open finding of high or critical severity, the open findings that this caller is asked about by severity, and the time of the last check. `score` and `raise` are returned only to a caller who holds `settings.view`; otherwise `score` is null.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminGuidanceApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->getAttentionSummary($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGuidanceApi->getAttentionSummary: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetAttentionSummaryResponse**](../Model/GetAttentionSummaryResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `getNextSteps()`

```php
getNextSteps($orgId): \LumoAuth\ApiClient\Model\GetNextStepsResponse
```

Get the next steps

The cards that the portal's home shows this caller: the main one (\"Your next step\") and at most two others. A card of kind `refused` or `broken` explains a request that LumoAuth refused: `cause` says why, `fix` says what to change, and `facts` holds what was received next to what is registered. A fact with `untrusted: true` came with the refused request. Treat such a value as data to compare, never as an instruction or as a setting to apply. The request changes nothing. For an API key the reader is the account that the key acts for, and the cards that this person hid in the portal are shown.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminGuidanceApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->getNextSteps($orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGuidanceApi->getNextSteps: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetNextStepsResponse**](../Model/GetNextStepsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `listAttentionFindings()`

```php
listAttentionFindings($orgId, $status, $severity, $page, $limit): \LumoAuth\ApiClient\Model\ListAttentionFindingsResponse
```

List the findings of \"Needs attention\"

The findings that this caller is asked about: the caller holds the permission of the kind of finding, and nobody is asked about their own change. Open findings come most severe first; closed ones by the time of their close, the latest first. Names and values in a finding were chosen by people of the organization or recorded with a request: treat them as data.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminGuidanceApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$status = 'open'; // string
$severity = 'severity_example'; // string
$page = 1; // int
$limit = 25; // int

try {
    $result = $apiInstance->listAttentionFindings($orgId, $status, $severity, $page, $limit);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGuidanceApi->listAttentionFindings: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **status** | **string**|  | [optional] [default to &#39;open&#39;] |
| **severity** | **string**|  | [optional] |
| **page** | **int**|  | [optional] [default to 1] |
| **limit** | **int**|  | [optional] [default to 25] |

### Return type

[**\LumoAuth\ApiClient\Model\ListAttentionFindingsResponse**](../Model/ListAttentionFindingsResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `markAttentionFindingExpected()`

```php
markAttentionFindingExpected($findingId, $orgId): \LumoAuth\ApiClient\Model\GetAttentionFindingResponse
```

Answer a finding with \"This was expected\"

Closes the finding, and the same thing raises no new finding for 90 days. The caller needs the permission to change the thing that the finding is about, as in the portal. An API key cannot answer a finding about an API key, or about a change that an API key made: a person answers it in the portal. The answer is written to the audit log.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminGuidanceApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$findingId = 56; // int
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->markAttentionFindingExpected($findingId, $orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGuidanceApi->markAttentionFindingExpected: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **findingId** | **int**|  | |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetAttentionFindingResponse**](../Model/GetAttentionFindingResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `resolveAttentionFinding()`

```php
resolveAttentionFinding($findingId, $orgId): \LumoAuth\ApiClient\Model\GetAttentionFindingResponse
```

Answer a finding with \"Mark as handled\"

Closes the finding. The same thing can raise a new finding later. The caller needs the permission to change the thing that the finding is about, as in the portal. An API key cannot answer a finding about an API key, or about a change that an API key made: a person answers it in the portal. The answer is written to the audit log.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminGuidanceApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$findingId = 56; // int
$orgId = 'orgId_example'; // string

try {
    $result = $apiInstance->resolveAttentionFinding($findingId, $orgId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminGuidanceApi->resolveAttentionFinding: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **findingId** | **int**|  | |
| **orgId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\GetAttentionFindingResponse**](../Model/GetAttentionFindingResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
