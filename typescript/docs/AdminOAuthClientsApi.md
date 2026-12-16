# AdminOAuthClientsApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**adminClientsCimdCheck**](#adminclientscimdcheck) | **POST** /orgs/{orgId}/api/v1/admin/clients/cimd/check | Check a Client ID Metadata Document|
|[**adminClientsGetBranding**](#adminclientsgetbranding) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Get an OAuth client\&#39;s login and consent page branding|
|[**createAuthorizationDetailsType**](#createauthorizationdetailstype) | **POST** /orgs/{orgId}/api/v1/admin/authorization-details-types | Create an authorization details type|
|[**createClient**](#createclient) | **POST** /orgs/{orgId}/api/v1/admin/clients | Create an OAuth client|
|[**deleteAuthorizationDetailsType**](#deleteauthorizationdetailstype) | **DELETE** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Delete an authorization details type|
|[**deleteClient**](#deleteclient) | **DELETE** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Delete an OAuth client|
|[**disableClient**](#disableclient) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/disable | Disable an OAuth client|
|[**enableClient**](#enableclient) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/enable | Enable an OAuth client|
|[**getAuthorizationDetailsType**](#getauthorizationdetailstype) | **GET** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Get an authorization details type|
|[**getClient**](#getclient) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Get an OAuth client|
|[**listAuthorizationDetailsTypes**](#listauthorizationdetailstypes) | **GET** /orgs/{orgId}/api/v1/admin/authorization-details-types | List the organization\&#39;s authorization details types|
|[**listClientScopes**](#listclientscopes) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | List the scopes granted to an OAuth client|
|[**listClients**](#listclients) | **GET** /orgs/{orgId}/api/v1/admin/clients | List OAuth clients|
|[**patchAdminClientsUpdateBranding**](#patchadminclientsupdatebranding) | **PATCH** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Change keys of an OAuth client\&#39;s login and/or consent page branding|
|[**patchClient**](#patchclient) | **PATCH** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client|
|[**putAdminClientsUpdateBranding**](#putadminclientsupdatebranding) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Replace an OAuth client\&#39;s login and/or consent page branding|
|[**rotateClientSecret**](#rotateclientsecret) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/rotate-secret | Rotate an OAuth client secret|
|[**setClientScopes**](#setclientscopes) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | Replace the scopes granted to an OAuth client|
|[**updateAuthorizationDetailsType**](#updateauthorizationdetailstype) | **PATCH** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Update an authorization details type (only the fields that are sent change; type cannot change)|
|[**updateClient**](#updateclient) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client (same as PATCH: only the fields that are sent change)|

# **adminClientsCimdCheck**
> AdminClientsCimdCheckResponse adminClientsCimdCheck(adminClientsCimdCheckRequest)

Fetches and validates the metadata document at `client_id` exactly as the authorization server does (SSRF guard, domain allow-list, size and content-type limits, schema rules) and returns the effective client: redirect URIs, grant types and scopes after the organization policy is applied, plus what the document asked for that was dropped. Works even while CIMD is switched off for the organization (`enabled: false`), so a document can be validated before the switch is flipped. Nothing is registered or stored. `refresh: true` discards the cached copy first.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    AdminClientsCimdCheckRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let adminClientsCimdCheckRequest: AdminClientsCimdCheckRequest; //

const { status, data } = await apiInstance.adminClientsCimdCheck(
    orgId,
    adminClientsCimdCheckRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminClientsCimdCheckRequest** | **AdminClientsCimdCheckRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminClientsCimdCheckResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Check result (ok&#x3D;false is still 200: the document was reachable for inspection but rejected) |  -  |
|**422** | validation_error: client_id missing |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminClientsGetBranding**
> AdminClientsGetBrandingResponse adminClientsGetBranding()

Needs `branding.view` and `clients.view`. Login settings use the same keys as the organization branding settings (GET /settings/branding); a missing or null value means \"same as the organization\".

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.adminClientsGetBranding(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**AdminClientsGetBrandingResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Branding of the application |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **createAuthorizationDetailsType**
> CreateAuthorizationDetailsTypeResponse createAuthorizationDetailsType(authorizationDetailsTypeWrite)


### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    AuthorizationDetailsTypeWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let authorizationDetailsTypeWrite: AuthorizationDetailsTypeWrite; //

const { status, data } = await apiInstance.createAuthorizationDetailsType(
    orgId,
    authorizationDetailsTypeWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **authorizationDetailsTypeWrite** | **AuthorizationDetailsTypeWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**CreateAuthorizationDetailsTypeResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Created |  -  |
|**400** | A field is missing or invalid (the message says which). |  -  |
|**409** | The organization already has a type with this identifier, or has 50 types. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **createClient**
> CreateClientResponse createClient(oAuthClientWrite)


### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    OAuthClientWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let oAuthClientWrite: OAuthClientWrite; //

const { status, data } = await apiInstance.createClient(
    orgId,
    oAuthClientWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **oAuthClientWrite** | **OAuthClientWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**CreateClientResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Created. For a confidential client the plaintext secret is included once and never shown again; a public client (isConfidential false) has no secret and the field is absent |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deleteAuthorizationDetailsType**
> MessageResponse deleteAuthorizationDetailsType()

Takes the type off every application of the organization. Tokens already issued keep their details until they expire; refreshed tokens no longer carry details of this type.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let typeId: string; // (default to undefined)

const { status, data } = await apiInstance.deleteAuthorizationDetailsType(
    orgId,
    typeId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **typeId** | [**string**] |  | defaults to undefined|


### Return type

**MessageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Deleted |  -  |
|**404** | Not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deleteClient**
> MessageResponse deleteClient()

Deletes a registered client and revokes its tokens. A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403. A client that registered itself (an external client from a Client ID Metadata Document, or a connection to the LumoAuth MCP server) is never deleted (409): disable it to refuse it in the organization.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.deleteClient(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**MessageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Deleted |  -  |
|**403** | The client holds a privilege that the caller may not hand out |  -  |
|**404** | OAuth client not found |  -  |
|**409** | The client registered itself and cannot be deleted |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **disableClient**
> EnableClientResponse disableClient()


### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.disableClient(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**EnableClientResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Client disabled (summary fields only) |  -  |
|**404** | Client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **enableClient**
> EnableClientResponse enableClient()

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.enableClient(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**EnableClientResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Client enabled (summary fields only) |  -  |
|**403** | The client holds a privilege that the caller may not hand out |  -  |
|**404** | Client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getAuthorizationDetailsType**
> GetAuthorizationDetailsTypeResponse getAuthorizationDetailsType()


### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let typeId: string; // (default to undefined)

const { status, data } = await apiInstance.getAuthorizationDetailsType(
    orgId,
    typeId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **typeId** | [**string**] |  | defaults to undefined|


### Return type

**GetAuthorizationDetailsTypeResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The type |  -  |
|**404** | Not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getClient**
> GetClientResponse getClient()


### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.getClient(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**GetClientResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | OAuth client (detailed) |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listAuthorizationDetailsTypes**
> ListAuthorizationDetailsTypesResponse listAuthorizationDetailsTypes()

The RFC 9396 authorization details types that the organization\'s applications may request in a user sign-in (authorization_details). Discovery lists their identifiers as authorization_details_types_supported.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.listAuthorizationDetailsTypes(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**ListAuthorizationDetailsTypesResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Types, ordered by identifier |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listClientScopes**
> ListClientScopesResponse listClientScopes()


### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.listClientScopes(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**ListClientScopesResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Scope names |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listClients**
> ListClientsResponse listClients()


### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let page: number; //Page number. (optional) (default to 1)
let limit: number; //Clients per page (1 to 100). (optional) (default to 25)
let search: string; //Clients whose name or client ID contains this text (case-sensitive). (optional) (default to undefined)
let isPublic: boolean; //Only public (`true`) or only confidential (`false`) clients. (optional) (default to undefined)

const { status, data } = await apiInstance.listClients(
    orgId,
    page,
    limit,
    search,
    isPublic
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **page** | [**number**] | Page number. | (optional) defaults to 1|
| **limit** | [**number**] | Clients per page (1 to 100). | (optional) defaults to 25|
| **search** | [**string**] | Clients whose name or client ID contains this text (case-sensitive). | (optional) defaults to undefined|
| **isPublic** | [**boolean**] | Only public (&#x60;true&#x60;) or only confidential (&#x60;false&#x60;) clients. | (optional) defaults to undefined|


### Return type

**ListClientsResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | OAuth clients (summary fields only) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminClientsUpdateBranding**
> PatchAdminClientsUpdateBrandingResponse patchAdminClientsUpdateBranding()

Needs `branding.edit` and `clients.edit`, as the Branding tab of the application in the portal does.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    AdminClientsGetBrandingResponseData
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)
let adminClientsGetBrandingResponseData: AdminClientsGetBrandingResponseData; // (optional)

const { status, data } = await apiInstance.patchAdminClientsUpdateBranding(
    orgId,
    clientId,
    adminClientsGetBrandingResponseData
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminClientsGetBrandingResponseData** | **AdminClientsGetBrandingResponseData**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**PatchAdminClientsUpdateBrandingResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated branding |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchClient**
> UpdateClientResponse patchClient(oAuthClientWrite)

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    OAuthClientWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)
let oAuthClientWrite: OAuthClientWrite; //

const { status, data } = await apiInstance.patchClient(
    orgId,
    clientId,
    oAuthClientWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **oAuthClientWrite** | **OAuthClientWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**UpdateClientResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated OAuth client (detailed) |  -  |
|**403** | The client holds a privilege that the caller may not hand out, or the change itself is not allowed |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminClientsUpdateBranding**
> PutAdminClientsUpdateBrandingResponse putAdminClientsUpdateBranding()

Needs `branding.edit` and `clients.edit`, as the Branding tab of the application in the portal does.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    PutAdminClientsUpdateBrandingRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)
let putAdminClientsUpdateBrandingRequest: PutAdminClientsUpdateBrandingRequest; // (optional)

const { status, data } = await apiInstance.putAdminClientsUpdateBranding(
    orgId,
    clientId,
    putAdminClientsUpdateBrandingRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAdminClientsUpdateBrandingRequest** | **PutAdminClientsUpdateBrandingRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**PutAdminClientsUpdateBrandingResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated branding |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **rotateClientSecret**
> RotateClientSecretResponse rotateClientSecret()

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.rotateClientSecret(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**RotateClientSecretResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Rotated — the new plaintext secret is included once and never shown again |  -  |
|**400** | The client authenticates with a key (private_key_jwt, or a FAPI 2.0 profile) and has no client secret |  -  |
|**403** | The client holds a privilege that the caller may not hand out |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **setClientScopes**
> SetClientScopesResponse setClientScopes(setClientScopesRequest)

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403. Adding such a scope needs the same standing.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    SetClientScopesRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)
let setClientScopesRequest: SetClientScopesRequest; //

const { status, data } = await apiInstance.setClientScopes(
    orgId,
    clientId,
    setClientScopesRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **setClientScopesRequest** | **SetClientScopesRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**SetClientScopesResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**403** | A privileged scope is added, or the client holds one, and the caller may not hand it out |  -  |
|**200** | Updated scope names |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **updateAuthorizationDetailsType**
> CreateAuthorizationDetailsTypeResponse updateAuthorizationDetailsType(authorizationDetailsTypeWrite)


### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    AuthorizationDetailsTypeWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let typeId: string; // (default to undefined)
let authorizationDetailsTypeWrite: AuthorizationDetailsTypeWrite; //

const { status, data } = await apiInstance.updateAuthorizationDetailsType(
    orgId,
    typeId,
    authorizationDetailsTypeWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **authorizationDetailsTypeWrite** | **AuthorizationDetailsTypeWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **typeId** | [**string**] |  | defaults to undefined|


### Return type

**CreateAuthorizationDetailsTypeResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated |  -  |
|**400** | A field is invalid, or the request tries to change type. |  -  |
|**404** | Not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **updateClient**
> UpdateClientResponse updateClient(oAuthClientWrite)

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

### Example

```typescript
import {
    AdminOAuthClientsApi,
    Configuration,
    OAuthClientWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminOAuthClientsApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)
let oAuthClientWrite: OAuthClientWrite; //

const { status, data } = await apiInstance.updateClient(
    orgId,
    clientId,
    oAuthClientWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **oAuthClientWrite** | **OAuthClientWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**UpdateClientResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated OAuth client (detailed) |  -  |
|**403** | The client holds a privilege that the caller may not hand out, or the change itself is not allowed |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

