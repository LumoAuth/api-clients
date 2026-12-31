# LumoAuth\ApiClient\AdminMcpApi

All URIs are relative to https://app.lumoauth.dev, except if the operation defines another base path.

| Method | HTTP request | Description |
| ------------- | ------------- | ------------- |
| [**adminMcpLocalServersReady()**](AdminMcpApi.md#adminMcpLocalServersReady) | **POST** /orgs/{orgId}/api/v1/admin/mcp/local-servers | Register an MCP server on localhost, or get a new key for it |
| [**adminMcpServersCreate()**](AdminMcpApi.md#adminMcpServersCreate) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers | Register an MCP server |
| [**adminMcpServersDelete()**](AdminMcpApi.md#adminMcpServersDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Delete an MCP server |
| [**adminMcpServersGet()**](AdminMcpApi.md#adminMcpServersGet) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Get an MCP server |
| [**adminMcpServersGrantsList()**](AdminMcpApi.md#adminMcpServersGrantsList) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants | List the agents allowed to call tools of an MCP server |
| [**adminMcpServersGrantsRemove()**](AdminMcpApi.md#adminMcpServersGrantsRemove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Remove every grant of an agent on an MCP server |
| [**adminMcpServersGrantsSet()**](AdminMcpApi.md#adminMcpServersGrantsSet) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Set the tools of an MCP server that an agent may call |
| [**adminMcpServersList()**](AdminMcpApi.md#adminMcpServersList) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers | List MCP servers |
| [**adminMcpServersServerKeyCreate()**](AdminMcpApi.md#adminMcpServersServerKeyCreate) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Create or replace the server key of an MCP server |
| [**adminMcpServersServerKeyRevoke()**](AdminMcpApi.md#adminMcpServersServerKeyRevoke) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Remove every server key of an MCP server |
| [**adminMcpServersToolsApprove()**](AdminMcpApi.md#adminMcpServersToolsApprove) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/approve | Approve tool definitions of an MCP server |
| [**adminMcpServersToolsKind()**](AdminMcpApi.md#adminMcpServersToolsKind) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/kind | Set the kind of a tool of an MCP server |
| [**adminMcpServersToolsList()**](AdminMcpApi.md#adminMcpServersToolsList) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools | List the tools of an MCP server (tool inventory) |
| [**adminMcpServersUserGrantsList()**](AdminMcpApi.md#adminMcpServersUserGrantsList) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users | List the people allowed to call tools of an MCP server |
| [**adminMcpServersUserGrantsRemove()**](AdminMcpApi.md#adminMcpServersUserGrantsRemove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Remove every grant of a user on an MCP server |
| [**adminMcpServersUserGrantsSet()**](AdminMcpApi.md#adminMcpServersUserGrantsSet) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Set the tools of an MCP server that a user may call |
| [**patchAdminMcpServersUpdate()**](AdminMcpApi.md#patchAdminMcpServersUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server |
| [**putAdminMcpServersUpdate()**](AdminMcpApi.md#putAdminMcpServersUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server (same as PATCH: only the fields that are sent change) |


## `adminMcpLocalServersReady()`

```php
adminMcpLocalServersReady($orgId, $adminMcpLocalServersReadyRequest): \LumoAuth\ApiClient\Model\AdminMcpLocalServersReadyResponse
```

Register an MCP server on localhost, or get a new key for it

Registers an MCP server whose Resource URI is a loopback address in local development mode, and returns its server key once. When the address is registered already and the server is in local development mode, the call changes no setting and returns a new key; the earlier key stays valid for 24 hours. `npx lumoauth dev` uses this call. A public address is registered with POST /admin/mcp/servers.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$adminMcpLocalServersReadyRequest = new \LumoAuth\ApiClient\Model\AdminMcpLocalServersReadyRequest(); // \LumoAuth\ApiClient\Model\AdminMcpLocalServersReadyRequest

try {
    $result = $apiInstance->adminMcpLocalServersReady($orgId, $adminMcpLocalServersReadyRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpLocalServersReady: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **adminMcpLocalServersReadyRequest** | [**\LumoAuth\ApiClient\Model\AdminMcpLocalServersReadyRequest**](../Model/AdminMcpLocalServersReadyRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpLocalServersReadyResponse**](../Model/AdminMcpLocalServersReadyResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersCreate()`

```php
adminMcpServersCreate($orgId, $mcpServerWrite): \LumoAuth\ApiClient\Model\AdminMcpServersCreateResponse
```

Register an MCP server

The `resource_uri` is stored and returned in canonical form: lower-case scheme and host, no default port, no trailing slash, no dot segments. Token requests match it in any equivalent spelling.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$mcpServerWrite = new \LumoAuth\ApiClient\Model\McpServerWrite(); // \LumoAuth\ApiClient\Model\McpServerWrite

try {
    $result = $apiInstance->adminMcpServersCreate($orgId, $mcpServerWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **mcpServerWrite** | [**\LumoAuth\ApiClient\Model\McpServerWrite**](../Model/McpServerWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersCreateResponse**](../Model/AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersDelete()`

```php
adminMcpServersDelete($orgId, $serverId): \LumoAuth\ApiClient\Model\MessageResponse
```

Delete an MCP server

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->adminMcpServersDelete($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersDelete: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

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

## `adminMcpServersGet()`

```php
adminMcpServersGet($orgId, $serverId): \LumoAuth\ApiClient\Model\AdminMcpServersGetResponse
```

Get an MCP server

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->adminMcpServersGet($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersGet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersGetResponse**](../Model/AdminMcpServersGetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersGrantsList()`

```php
adminMcpServersGrantsList($orgId, $serverId, $agentId): \LumoAuth\ApiClient\Model\AdminMcpServersGrantsListResponse
```

List the agents allowed to call tools of an MCP server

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$agentId = 'agentId_example'; // string | Only the grants of this agent (agentId or numeric id).

try {
    $result = $apiInstance->adminMcpServersGrantsList($orgId, $serverId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersGrantsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **agentId** | **string**| Only the grants of this agent (agentId or numeric id). | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersGrantsListResponse**](../Model/AdminMcpServersGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersGrantsRemove()`

```php
adminMcpServersGrantsRemove($orgId, $serverId, $agentId): \LumoAuth\ApiClient\Model\AdminMcpServersGrantsRemoveResponse
```

Remove every grant of an agent on an MCP server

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$agentId = 'agentId_example'; // string

try {
    $result = $apiInstance->adminMcpServersGrantsRemove($orgId, $serverId, $agentId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersGrantsRemove: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **agentId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersGrantsRemoveResponse**](../Model/AdminMcpServersGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersGrantsSet()`

```php
adminMcpServersGrantsSet($orgId, $serverId, $agentId, $adminMcpServersGrantsSetRequest): \LumoAuth\ApiClient\Model\AdminMcpServersGrantsSetResponse
```

Set the tools of an MCP server that an agent may call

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$agentId = 'agentId_example'; // string
$adminMcpServersGrantsSetRequest = new \LumoAuth\ApiClient\Model\AdminMcpServersGrantsSetRequest(); // \LumoAuth\ApiClient\Model\AdminMcpServersGrantsSetRequest

try {
    $result = $apiInstance->adminMcpServersGrantsSet($orgId, $serverId, $agentId, $adminMcpServersGrantsSetRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersGrantsSet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **agentId** | **string**|  | |
| **adminMcpServersGrantsSetRequest** | [**\LumoAuth\ApiClient\Model\AdminMcpServersGrantsSetRequest**](../Model/AdminMcpServersGrantsSetRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersGrantsSetResponse**](../Model/AdminMcpServersGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersList()`

```php
adminMcpServersList($orgId, $page, $limit, $search): \LumoAuth\ApiClient\Model\AdminMcpServersListResponse
```

List MCP servers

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$page = 1; // int | Page number.
$limit = 25; // int | MCP servers per page (1 to 100).
$search = 'search_example'; // string | MCP servers whose name, server ID or resource URI contains this text (case-sensitive).

try {
    $result = $apiInstance->adminMcpServersList($orgId, $page, $limit, $search);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **page** | **int**| Page number. | [optional] [default to 1] |
| **limit** | **int**| MCP servers per page (1 to 100). | [optional] [default to 25] |
| **search** | **string**| MCP servers whose name, server ID or resource URI contains this text (case-sensitive). | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersListResponse**](../Model/AdminMcpServersListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersServerKeyCreate()`

```php
adminMcpServersServerKeyCreate($orgId, $serverId, $adminMcpServersServerKeyCreateRequest): \LumoAuth\ApiClient\Model\AdminMcpServersServerKeyCreateResponse
```

Create or replace the server key of an MCP server

The server key is the credential with which the MCP server asks LumoAuth as itself: for the stop check before a tool runs, for per-tool decisions and to report its tools. Without a body LumoAuth creates an Ed25519 key pair, returns the private half once (`server_key`, for the environment value LUMOAUTH_MCP_SERVER_KEY) and stores only the public half. With `public_key` it registers a key pair that you created yourself. A key that this call replaces stays valid for 24 hours, so you can deploy the new one without a gap.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$adminMcpServersServerKeyCreateRequest = new \LumoAuth\ApiClient\Model\AdminMcpServersServerKeyCreateRequest(); // \LumoAuth\ApiClient\Model\AdminMcpServersServerKeyCreateRequest

try {
    $result = $apiInstance->adminMcpServersServerKeyCreate($orgId, $serverId, $adminMcpServersServerKeyCreateRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersServerKeyCreate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **adminMcpServersServerKeyCreateRequest** | [**\LumoAuth\ApiClient\Model\AdminMcpServersServerKeyCreateRequest**](../Model/AdminMcpServersServerKeyCreateRequest.md)|  | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersServerKeyCreateResponse**](../Model/AdminMcpServersServerKeyCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersServerKeyRevoke()`

```php
adminMcpServersServerKeyRevoke($orgId, $serverId): \LumoAuth\ApiClient\Model\MessageResponse
```

Remove every server key of an MCP server

After this the MCP server can no longer ask LumoAuth as itself. A server that still runs with the removed key then refuses tool calls until a new key is deployed.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->adminMcpServersServerKeyRevoke($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersServerKeyRevoke: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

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

## `adminMcpServersToolsApprove()`

```php
adminMcpServersToolsApprove($orgId, $serverId, $adminMcpServersToolsApproveRequest): \LumoAuth\ApiClient\Model\AdminMcpServersToolsApproveResponse
```

Approve tool definitions of an MCP server

Makes a waiting definition the approved one (the pin). Name each tool with the hash that you reviewed (`waiting_hash` from the tool list): if the server reported another definition in the meantime the call answers 409 and approves nothing. To approve everything that waits, send `\"all\": true` with `waiting_version` from the tool list that you reviewed: if anything was added to, changed in or taken out of the waiting list since then, the call answers 409 and approves nothing. A 409 carries `waiting_version` and `waiting` (name and hash of each waiting definition) as they are now.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$adminMcpServersToolsApproveRequest = new \LumoAuth\ApiClient\Model\AdminMcpServersToolsApproveRequest(); // \LumoAuth\ApiClient\Model\AdminMcpServersToolsApproveRequest

try {
    $result = $apiInstance->adminMcpServersToolsApprove($orgId, $serverId, $adminMcpServersToolsApproveRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersToolsApprove: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **adminMcpServersToolsApproveRequest** | [**\LumoAuth\ApiClient\Model\AdminMcpServersToolsApproveRequest**](../Model/AdminMcpServersToolsApproveRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersToolsApproveResponse**](../Model/AdminMcpServersToolsApproveResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersToolsKind()`

```php
adminMcpServersToolsKind($orgId, $serverId, $adminMcpServersToolsKindRequest): \LumoAuth\ApiClient\Model\MessageResponse
```

Set the kind of a tool of an MCP server

The kind (`read`, `write`, `execute`, `external`, `destructive` or `admin`) decides which rule of the per-tool grants applies to the tool. By default it is the kind that the name and the annotations of the tool suggested when its definition was approved. `kind: null` returns to that default. The list of tools shows the kind that they suggest now as `suggested_kind`.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$adminMcpServersToolsKindRequest = new \LumoAuth\ApiClient\Model\AdminMcpServersToolsKindRequest(); // \LumoAuth\ApiClient\Model\AdminMcpServersToolsKindRequest

try {
    $result = $apiInstance->adminMcpServersToolsKind($orgId, $serverId, $adminMcpServersToolsKindRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersToolsKind: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **adminMcpServersToolsKindRequest** | [**\LumoAuth\ApiClient\Model\AdminMcpServersToolsKindRequest**](../Model/AdminMcpServersToolsKindRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\MessageResponse**](../Model/MessageResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersToolsList()`

```php
adminMcpServersToolsList($orgId, $serverId, $include, $state): \LumoAuth\ApiClient\Model\AdminMcpServersToolsListResponse
```

List the tools of an MCP server (tool inventory)

The tools that the MCP server reported, each with its state: `approved`, `new` (never approved) or `changed` (a definition that differs from the approved one waits). A tool whose name cannot be granted (`grantable: false`) stays `new`, has no `waiting_hash` and cannot be approved. `include=definitions` adds the approved and the waiting definition of each tool.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$include = 'include_example'; // string
$state = 'state_example'; // string | Only tools in this state. `waiting` = new or changed.

try {
    $result = $apiInstance->adminMcpServersToolsList($orgId, $serverId, $include, $state);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersToolsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **include** | **string**|  | [optional] |
| **state** | **string**| Only tools in this state. &#x60;waiting&#x60; &#x3D; new or changed. | [optional] |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersToolsListResponse**](../Model/AdminMcpServersToolsListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersUserGrantsList()`

```php
adminMcpServersUserGrantsList($orgId, $serverId): \LumoAuth\ApiClient\Model\AdminMcpServersUserGrantsListResponse
```

List the people allowed to call tools of an MCP server

One entry per user with a grant of their own. People who are allowed through a group relation are not listed.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string

try {
    $result = $apiInstance->adminMcpServersUserGrantsList($orgId, $serverId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersUserGrantsList: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersUserGrantsListResponse**](../Model/AdminMcpServersUserGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersUserGrantsRemove()`

```php
adminMcpServersUserGrantsRemove($orgId, $serverId, $userId): \LumoAuth\ApiClient\Model\AdminMcpServersUserGrantsRemoveResponse
```

Remove every grant of a user on an MCP server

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$userId = 'userId_example'; // string

try {
    $result = $apiInstance->adminMcpServersUserGrantsRemove($orgId, $serverId, $userId);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersUserGrantsRemove: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **userId** | **string**|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersUserGrantsRemoveResponse**](../Model/AdminMcpServersUserGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `adminMcpServersUserGrantsSet()`

```php
adminMcpServersUserGrantsSet($orgId, $serverId, $userId, $adminMcpServersGrantsSetRequest): \LumoAuth\ApiClient\Model\AdminMcpServersUserGrantsSetResponse
```

Set the tools of an MCP server that a user may call

Needs `agents.edit` and `zanzibar.create`; taking a grant away with it also needs `zanzibar.delete`.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$userId = 'userId_example'; // string
$adminMcpServersGrantsSetRequest = new \LumoAuth\ApiClient\Model\AdminMcpServersGrantsSetRequest(); // \LumoAuth\ApiClient\Model\AdminMcpServersGrantsSetRequest

try {
    $result = $apiInstance->adminMcpServersUserGrantsSet($orgId, $serverId, $userId, $adminMcpServersGrantsSetRequest);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->adminMcpServersUserGrantsSet: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **userId** | **string**|  | |
| **adminMcpServersGrantsSetRequest** | [**\LumoAuth\ApiClient\Model\AdminMcpServersGrantsSetRequest**](../Model/AdminMcpServersGrantsSetRequest.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersUserGrantsSetResponse**](../Model/AdminMcpServersUserGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `patchAdminMcpServersUpdate()`

```php
patchAdminMcpServersUpdate($orgId, $serverId, $mcpServerWrite): \LumoAuth\ApiClient\Model\AdminMcpServersCreateResponse
```

Update an MCP server

Only the fields that are sent change; each is judged as on create. `resource_uri` cannot be changed (400): register a new server for another address. Changes apply to the next token request.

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$mcpServerWrite = new \LumoAuth\ApiClient\Model\McpServerWrite(); // \LumoAuth\ApiClient\Model\McpServerWrite

try {
    $result = $apiInstance->patchAdminMcpServersUpdate($orgId, $serverId, $mcpServerWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->patchAdminMcpServersUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **mcpServerWrite** | [**\LumoAuth\ApiClient\Model\McpServerWrite**](../Model/McpServerWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersCreateResponse**](../Model/AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)

## `putAdminMcpServersUpdate()`

```php
putAdminMcpServersUpdate($orgId, $serverId, $mcpServerWrite): \LumoAuth\ApiClient\Model\AdminMcpServersCreateResponse
```

Update an MCP server (same as PATCH: only the fields that are sent change)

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


$apiInstance = new LumoAuth\ApiClient\Api\AdminMcpApi(
    // If you want use custom http client, pass your client which implements `GuzzleHttp\ClientInterface`.
    // This is optional, `GuzzleHttp\Client` will be used as default.
    new GuzzleHttp\Client(),
    $config
);
$orgId = 'orgId_example'; // string
$serverId = 'serverId_example'; // string
$mcpServerWrite = new \LumoAuth\ApiClient\Model\McpServerWrite(); // \LumoAuth\ApiClient\Model\McpServerWrite

try {
    $result = $apiInstance->putAdminMcpServersUpdate($orgId, $serverId, $mcpServerWrite);
    print_r($result);
} catch (Exception $e) {
    echo 'Exception when calling AdminMcpApi->putAdminMcpServersUpdate: ', $e->getMessage(), PHP_EOL;
}
```

### Parameters

| Name | Type | Description  | Notes |
| ------------- | ------------- | ------------- | ------------- |
| **orgId** | **string**|  | |
| **serverId** | **string**|  | |
| **mcpServerWrite** | [**\LumoAuth\ApiClient\Model\McpServerWrite**](../Model/McpServerWrite.md)|  | |

### Return type

[**\LumoAuth\ApiClient\Model\AdminMcpServersCreateResponse**](../Model/AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../../README.md#ApiKeyAuth), [BearerAuth](../../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`

[[Back to top]](#) [[Back to API list]](../../README.md#endpoints)
[[Back to Model list]](../../README.md#models)
[[Back to README]](../../README.md)
