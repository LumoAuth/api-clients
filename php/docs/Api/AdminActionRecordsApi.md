# LumoAuth\ApiClient\AdminActionRecordsApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminActionRecordsExport()**](AdminActionRecordsApi.md#adminActionRecordsExport) | **GET** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file |
| [**adminActionRecordsGet()**](AdminActionRecordsApi.md#adminActionRecordsGet) | **GET** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it |
| [**adminActionRecordsList()**](AdminActionRecordsApi.md#adminActionRecordsList) | **GET** /orgs/{orgId}/api/v1/admin/action-records | List action records |


## `adminActionRecordsExport()`

```php
adminActionRecordsExport($orgId, $taskId, $traceId): \LumoAuth\ApiClient\Model\AdminActionRecordsExportResponse
```

Export the action records of one task or one trace as a signed file

Returns a JSON file with the records in chain order, each with its own signature, a signed manifest that binds the set, and the public keys. The file verifies offline. Give taskId, traceId or both. At most 2,000 records; a larger selection is refused. The export is written to the audit log.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminActionRecordsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$taskId = 'taskId_example'; // string
$traceId = 'traceId_example'; // string

try {
    $result = $apiInstance->adminActionRecordsExport($orgId, $taskId, $traceId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminActionRecordsApi->adminActionRecordsExport: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **taskId** | **string**|  | [optional] |
| **traceId** | **string**|  | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminActionRecordsExportResponse**](../Model/AdminActionRecordsExportResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminActionRecordsGet()`

```php
adminActionRecordsGet($orgId, $recordId): \LumoAuth\ApiClient\Model\AdminActionRecordsGetResponse
```

Get one action with the records that continue it

The decision record, and under `related` the records that refer to it with `ref`. For the request of an approval or of a just-in-time permission these are the answer, the token and each use of the grant. For a decision or a use they are the tool calls that the agent or an MCP server reported afterwards.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminActionRecordsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$recordId = 'recordId_example'; // string

try {
    $result = $apiInstance->adminActionRecordsGet($orgId, $recordId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminActionRecordsApi->adminActionRecordsGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **recordId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminActionRecordsGetResponse**](../Model/AdminActionRecordsGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminActionRecordsList()`

```php
adminActionRecordsList($orgId, $agentId, $event, $result, $kind, $traceId, $taskId, $grantId, $from, $to, $limit, $before): \LumoAuth\ApiClient\Model\AdminActionRecordsListResponse
```

List action records

Newest first. Page with `before`: pass the `seq` of the last record of a page to get the next older page.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminActionRecordsApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$agentId = 'agentId_example'; // string
$event = 'event_example'; // string
$result = 'result_example'; // string
$kind = 'kind_example'; // string | decision: LumoAuth decided. report: an agent told LumoAuth afterwards.
$traceId = 'traceId_example'; // string | The 32 hexadecimal characters of the W3C trace id.
$taskId = 'taskId_example'; // string
$grantId = approval:57; // string | The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls).
$from = new \DateTime('2013-10-20T19:20:30+01:00'); // \DateTime
$to = new \DateTime('2013-10-20T19:20:30+01:00'); // \DateTime
$limit = 50; // int
$before = 56; // int | Only records with a lower seq.

try {
    $result = $apiInstance->adminActionRecordsList($orgId, $agentId, $event, $result, $kind, $traceId, $taskId, $grantId, $from, $to, $limit, $before);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminActionRecordsApi->adminActionRecordsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **agentId** | **string**|  | [optional] |
| **event** | **string**|  | [optional] |
| **result** | **string**|  | [optional] |
| **kind** | **string**| decision: LumoAuth decided. report: an agent told LumoAuth afterwards. | [optional] |
| **traceId** | **string**| The 32 hexadecimal characters of the W3C trace id. | [optional] |
| **taskId** | **string**|  | [optional] |
| **grantId** | **string**| The &#x60;grantId&#x60; of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). | [optional] |
| **from** | **\DateTime**|  | [optional] |
| **to** | **\DateTime**|  | [optional] |
| **limit** | **int**|  | [optional] [default to 50] |
| **before** | **int**| Only records with a lower seq. | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminActionRecordsListResponse**](../Model/AdminActionRecordsListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
