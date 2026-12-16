# \AdminCrossAppAccessApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_cross_app_access_client_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_client_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client
[**admin_cross_app_access_client_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_client_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
[**admin_cross_app_access_issuers_create**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_create) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access
[**admin_cross_app_access_issuers_delete**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access
[**admin_cross_app_access_issuers_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access
[**admin_cross_app_access_issuers_list**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_list) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access
[**admin_cross_app_access_issuers_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change)
[**admin_cross_app_access_policies_create**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_create) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy
[**admin_cross_app_access_policies_delete**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy
[**admin_cross_app_access_policies_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy
[**admin_cross_app_access_policies_list**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_list) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies
[**admin_cross_app_access_policies_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change)



## admin_cross_app_access_client_get

> models::AdminCrossAppAccessClientGetResponse admin_cross_app_access_client_get(org_id, client_id)
Get the Cross App Access flags of an OAuth client

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**client_id** | **String** |  | [required] |

### Return type

[**models::AdminCrossAppAccessClientGetResponse**](AdminCrossAppAccessClientGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_client_update

> models::AdminCrossAppAccessClientUpdateResponse admin_cross_app_access_client_update(org_id, client_id, cross_app_access_client_write)
Set the Cross App Access flags of an OAuth client (only the fields that are sent change)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**client_id** | **String** |  | [required] |
**cross_app_access_client_write** | [**CrossAppAccessClientWrite**](CrossAppAccessClientWrite.md) |  | [required] |

### Return type

[**models::AdminCrossAppAccessClientUpdateResponse**](AdminCrossAppAccessClientUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_issuers_create

> models::AdminCrossAppAccessIssuersCreateResponse admin_cross_app_access_issuers_create(org_id, cross_app_access_issuer_write)
Register a trusted issuer of Cross App Access

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**cross_app_access_issuer_write** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  | [required] |

### Return type

[**models::AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_issuers_delete

> models::MessageResponse admin_cross_app_access_issuers_delete(org_id, issuer_id)
Remove a trusted issuer of Cross App Access

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**issuer_id** | **String** |  | [required] |

### Return type

[**models::MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_issuers_get

> models::AdminCrossAppAccessIssuersGetResponse admin_cross_app_access_issuers_get(org_id, issuer_id)
Get a trusted issuer of Cross App Access

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**issuer_id** | **String** |  | [required] |

### Return type

[**models::AdminCrossAppAccessIssuersGetResponse**](AdminCrossAppAccessIssuersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_issuers_list

> models::AdminCrossAppAccessIssuersListResponse admin_cross_app_access_issuers_list(org_id)
List the trusted issuers of Cross App Access

The external identity providers whose identity assertions the organization accepts, newest first.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::AdminCrossAppAccessIssuersListResponse**](AdminCrossAppAccessIssuersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_issuers_update

> models::AdminCrossAppAccessIssuersCreateResponse admin_cross_app_access_issuers_update(org_id, issuer_id, cross_app_access_issuer_write)
Update a trusted issuer of Cross App Access (only the fields that are sent change)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**issuer_id** | **String** |  | [required] |
**cross_app_access_issuer_write** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  | [required] |

### Return type

[**models::AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_policies_create

> models::AdminCrossAppAccessPoliciesCreateResponse admin_cross_app_access_policies_create(org_id, cross_app_access_policy_write)
Create a Cross App Access grant policy

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**cross_app_access_policy_write** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  | [required] |

### Return type

[**models::AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_policies_delete

> models::MessageResponse admin_cross_app_access_policies_delete(org_id, policy_id)
Delete a Cross App Access grant policy

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**policy_id** | **String** |  | [required] |

### Return type

[**models::MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_policies_get

> models::AdminCrossAppAccessPoliciesGetResponse admin_cross_app_access_policies_get(org_id, policy_id)
Get a Cross App Access grant policy

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**policy_id** | **String** |  | [required] |

### Return type

[**models::AdminCrossAppAccessPoliciesGetResponse**](AdminCrossAppAccessPoliciesGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_policies_list

> models::AdminCrossAppAccessPoliciesListResponse admin_cross_app_access_policies_list(org_id)
List the Cross App Access grant policies

Which application may obtain identity assertions for which authorization server, newest first.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::AdminCrossAppAccessPoliciesListResponse**](AdminCrossAppAccessPoliciesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_cross_app_access_policies_update

> models::AdminCrossAppAccessPoliciesCreateResponse admin_cross_app_access_policies_update(org_id, policy_id, cross_app_access_policy_write)
Update a Cross App Access grant policy (only the fields that are sent change)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**policy_id** | **String** |  | [required] |
**cross_app_access_policy_write** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  | [required] |

### Return type

[**models::AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

