# AdminExternalUserIssuersApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**checkExternalUserToken**](#checkexternalusertoken) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers/check | Check a token of an identity provider|
|[**createExternalUserIssuer**](#createexternaluserissuer) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers | Register an identity provider for users|
|[**deleteExternalUserIssuer**](#deleteexternaluserissuer) | **DELETE** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Remove a registered identity provider for users|
|[**getExternalUserIssuer**](#getexternaluserissuer) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Get a registered identity provider for users|
|[**listExternalUserIssuers**](#listexternaluserissuers) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers | List the registered identity providers for users|
|[**updateExternalUserIssuer**](#updateexternaluserissuer) | **PATCH** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Change a registered identity provider for users|

# **checkExternalUserToken**
> AdminAgentsGetResponse checkExternalUserToken(checkExternalUserTokenRequest)

Runs the checks that the token endpoint makes on a token of a registered identity provider and reports each one. Nothing is stored or changed, no account is created, and the token is not logged. Use a token of a test user. At most 20 checks per minute for one caller.

### Example

```typescript
import {
    AdminExternalUserIssuersApi,
    Configuration,
    CheckExternalUserTokenRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminExternalUserIssuersApi(configuration);

let orgId: string; // (default to undefined)
let checkExternalUserTokenRequest: CheckExternalUserTokenRequest; //

const { status, data } = await apiInstance.checkExternalUserToken(
    orgId,
    checkExternalUserTokenRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **checkExternalUserTokenRequest** | **CheckExternalUserTokenRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentsGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The result: accepted, registrationId, registrationName, enabled, checks (each with check, label and state: passed, failed, not_reached or not_asked), failedCheck, fix, and for an accepted token subject, knownUser and expiresInSeconds. |  -  |
|**400** | invalid_request: token is missing, not a string or too long |  -  |
|**404** | No registration has this id, or none has the issuer of the token |  -  |
|**429** | Too many checks; Retry-After says when to try again |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **createExternalUserIssuer**
> CreateExternalUserIssuerResponse createExternalUserIssuer(createExternalUserIssuerRequest)

Registers an outside issuer whose tokens prove which user an agent acts for. From then on an agent on the list can exchange a token of that issuer at the token endpoint. The plan sets how many registrations an organization may have. A call with a user token needs a sign-in in the last 10 minutes.

### Example

```typescript
import {
    AdminExternalUserIssuersApi,
    Configuration,
    CreateExternalUserIssuerRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminExternalUserIssuersApi(configuration);

let orgId: string; // (default to undefined)
let createExternalUserIssuerRequest: CreateExternalUserIssuerRequest; //

const { status, data } = await apiInstance.createExternalUserIssuer(
    orgId,
    createExternalUserIssuerRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **createExternalUserIssuerRequest** | **CreateExternalUserIssuerRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**CreateExternalUserIssuerResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | The registration |  -  |
|**400** | invalid_request: a field is missing, unknown or malformed; details.field names it |  -  |
|**403** | forbidden: the list names a scope or an agent that you may not give; feature_not_in_plan or plan_limit_reached: the plan does not allow the registration |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deleteExternalUserIssuer**
> DeleteExternalUserIssuerResponse deleteExternalUserIssuer()

The token endpoint refuses the tokens of this issuer from now on, and the tokens that agents hold for its users are ended. The accounts stay in the users list: no agent can get a token for them, and they cannot sign in. A later registration of the same issuer creates new accounts. A call with a user token needs a sign-in in the last 10 minutes.

### Example

```typescript
import {
    AdminExternalUserIssuersApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminExternalUserIssuersApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.deleteExternalUserIssuer(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**DeleteExternalUserIssuerResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Removed |  -  |
|**404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getExternalUserIssuer**
> CreateExternalUserIssuerResponse getExternalUserIssuer()


### Example

```typescript
import {
    AdminExternalUserIssuersApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminExternalUserIssuersApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.getExternalUserIssuer(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**CreateExternalUserIssuerResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The registration |  -  |
|**404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listExternalUserIssuers**
> ListExternalUserIssuersResponse listExternalUserIssuers()

Every registration of the organization, newest first, each with the number of accounts that it has created.

### Example

```typescript
import {
    AdminExternalUserIssuersApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminExternalUserIssuersApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.listExternalUserIssuers(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**ListExternalUserIssuersResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The registrations |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **updateExternalUserIssuer**
> UpdateExternalUserIssuerResponse updateExternalUserIssuer(updateExternalUserIssuerRequest)

Changes the fields that you send; the others keep their value. The issuer cannot be changed. A change of the keys, audiences, authorized parties, required claims or scopes, and switching the registration off, end the tokens that agents hold for its users. Removing an agent ends the tokens of that agent. Switching a registration on needs the plan feature; every other change does not. A call with a user token needs a sign-in in the last 10 minutes.

### Example

```typescript
import {
    AdminExternalUserIssuersApi,
    Configuration,
    UpdateExternalUserIssuerRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminExternalUserIssuersApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)
let updateExternalUserIssuerRequest: UpdateExternalUserIssuerRequest; //

const { status, data } = await apiInstance.updateExternalUserIssuer(
    orgId,
    id,
    updateExternalUserIssuerRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **updateExternalUserIssuerRequest** | **UpdateExternalUserIssuerRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**UpdateExternalUserIssuerResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The registration, the parts that changed and the number of tokens that were ended |  -  |
|**400** | invalid_request: a field is unknown or malformed; details.field names it |  -  |
|**403** | forbidden: the change names a scope or an agent that you may not give; feature_not_in_plan: switching on needs the plan feature; plan_limit_reached: switching on needs a free place of the plan\&#39;s number of registrations |  -  |
|**404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

