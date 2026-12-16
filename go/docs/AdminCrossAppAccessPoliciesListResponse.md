# AdminCrossAppAccessPoliciesListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**[]CrossAppAccessPolicy**](CrossAppAccessPolicy.md) |  | [optional] 
**Meta** | Pointer to [**ListAuthorizationDetailsTypesResponseMeta**](ListAuthorizationDetailsTypesResponseMeta.md) |  | [optional] 
**Pagination** | Pointer to [**PaginationMeta**](PaginationMeta.md) |  | [optional] 

## Methods

### NewAdminCrossAppAccessPoliciesListResponse

`func NewAdminCrossAppAccessPoliciesListResponse() *AdminCrossAppAccessPoliciesListResponse`

NewAdminCrossAppAccessPoliciesListResponse instantiates a new AdminCrossAppAccessPoliciesListResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminCrossAppAccessPoliciesListResponseWithDefaults

`func NewAdminCrossAppAccessPoliciesListResponseWithDefaults() *AdminCrossAppAccessPoliciesListResponse`

NewAdminCrossAppAccessPoliciesListResponseWithDefaults instantiates a new AdminCrossAppAccessPoliciesListResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminCrossAppAccessPoliciesListResponse) GetData() []CrossAppAccessPolicy`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminCrossAppAccessPoliciesListResponse) GetDataOk() (*[]CrossAppAccessPolicy, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminCrossAppAccessPoliciesListResponse) SetData(v []CrossAppAccessPolicy)`

SetData sets Data field to given value.

### HasData

`func (o *AdminCrossAppAccessPoliciesListResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetMeta

`func (o *AdminCrossAppAccessPoliciesListResponse) GetMeta() ListAuthorizationDetailsTypesResponseMeta`

GetMeta returns the Meta field if non-nil, zero value otherwise.

### GetMetaOk

`func (o *AdminCrossAppAccessPoliciesListResponse) GetMetaOk() (*ListAuthorizationDetailsTypesResponseMeta, bool)`

GetMetaOk returns a tuple with the Meta field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMeta

`func (o *AdminCrossAppAccessPoliciesListResponse) SetMeta(v ListAuthorizationDetailsTypesResponseMeta)`

SetMeta sets Meta field to given value.

### HasMeta

`func (o *AdminCrossAppAccessPoliciesListResponse) HasMeta() bool`

HasMeta returns a boolean if a field has been set.

### GetPagination

`func (o *AdminCrossAppAccessPoliciesListResponse) GetPagination() PaginationMeta`

GetPagination returns the Pagination field if non-nil, zero value otherwise.

### GetPaginationOk

`func (o *AdminCrossAppAccessPoliciesListResponse) GetPaginationOk() (*PaginationMeta, bool)`

GetPaginationOk returns a tuple with the Pagination field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPagination

`func (o *AdminCrossAppAccessPoliciesListResponse) SetPagination(v PaginationMeta)`

SetPagination sets Pagination field to given value.

### HasPagination

`func (o *AdminCrossAppAccessPoliciesListResponse) HasPagination() bool`

HasPagination returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


