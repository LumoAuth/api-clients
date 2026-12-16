# AdminCrossAppAccessIssuersListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**[]CrossAppAccessIssuer**](CrossAppAccessIssuer.md) |  | [optional] 
**Meta** | Pointer to [**ListAuthorizationDetailsTypesResponseMeta**](ListAuthorizationDetailsTypesResponseMeta.md) |  | [optional] 
**Pagination** | Pointer to [**PaginationMeta**](PaginationMeta.md) |  | [optional] 

## Methods

### NewAdminCrossAppAccessIssuersListResponse

`func NewAdminCrossAppAccessIssuersListResponse() *AdminCrossAppAccessIssuersListResponse`

NewAdminCrossAppAccessIssuersListResponse instantiates a new AdminCrossAppAccessIssuersListResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminCrossAppAccessIssuersListResponseWithDefaults

`func NewAdminCrossAppAccessIssuersListResponseWithDefaults() *AdminCrossAppAccessIssuersListResponse`

NewAdminCrossAppAccessIssuersListResponseWithDefaults instantiates a new AdminCrossAppAccessIssuersListResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminCrossAppAccessIssuersListResponse) GetData() []CrossAppAccessIssuer`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminCrossAppAccessIssuersListResponse) GetDataOk() (*[]CrossAppAccessIssuer, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminCrossAppAccessIssuersListResponse) SetData(v []CrossAppAccessIssuer)`

SetData sets Data field to given value.

### HasData

`func (o *AdminCrossAppAccessIssuersListResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetMeta

`func (o *AdminCrossAppAccessIssuersListResponse) GetMeta() ListAuthorizationDetailsTypesResponseMeta`

GetMeta returns the Meta field if non-nil, zero value otherwise.

### GetMetaOk

`func (o *AdminCrossAppAccessIssuersListResponse) GetMetaOk() (*ListAuthorizationDetailsTypesResponseMeta, bool)`

GetMetaOk returns a tuple with the Meta field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMeta

`func (o *AdminCrossAppAccessIssuersListResponse) SetMeta(v ListAuthorizationDetailsTypesResponseMeta)`

SetMeta sets Meta field to given value.

### HasMeta

`func (o *AdminCrossAppAccessIssuersListResponse) HasMeta() bool`

HasMeta returns a boolean if a field has been set.

### GetPagination

`func (o *AdminCrossAppAccessIssuersListResponse) GetPagination() PaginationMeta`

GetPagination returns the Pagination field if non-nil, zero value otherwise.

### GetPaginationOk

`func (o *AdminCrossAppAccessIssuersListResponse) GetPaginationOk() (*PaginationMeta, bool)`

GetPaginationOk returns a tuple with the Pagination field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPagination

`func (o *AdminCrossAppAccessIssuersListResponse) SetPagination(v PaginationMeta)`

SetPagination sets Pagination field to given value.

### HasPagination

`func (o *AdminCrossAppAccessIssuersListResponse) HasPagination() bool`

HasPagination returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


